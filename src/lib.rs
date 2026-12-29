use darling::{Error, FromMeta, ast::NestedMeta};
use proc_macro::{self, TokenStream};
use quote::{ToTokens, quote};
use syn::{Attribute, Fields, Index, Token, Visibility, parse_quote, punctuated::Punctuated};

#[derive(Debug, FromMeta)]
struct MacroArgs {
    /// Validation function for this struct
    validator: Option<syn::ExprPath>,

    /// Name for the new struct, by default FooBuilder for struct Foo.
    builder_name: Option<String>,

    /// Type for the error variant returned by the validation function.
    /// By default `Box<dyn Error>`
    error_type: Option<syn::Path>,

    /// If true, then the `build()` method will return `T` and panic if the validation function returns an error.
    /// Also, the builder type will implement `Into<T>`.
    /// Otherwise, the `build()` method will return `Result<T, E>`,
    /// and the builder type will implement `TryInto<T>`.
    panic_on_error: darling::util::Flag,

    /// If true, `T` implements `serde::Deserialize` by deserializing the builder
    /// and then converting it, so that deserialized values are always validated.
    /// Requires the calling crate to depend on `serde` with the `derive` feature.
    serde: darling::util::Flag,

    /// If true, `build()` is a `const fn`, so constants can be validated at compile time.
    const_fn: darling::util::Flag,
}

/// Generates a builder with the same fields as the struct, but all public,
/// and a `build()` method that validates it and converts it to the struct.
///
/// Because the builder is created with an ordinary struct literal,
/// forgetting a field is a compile error.
///
/// Arguments, all optional:
/// - `validator = path`: a `fn(&FooBuilder) -> Result<(), E>` to run before building.
/// - `error_type = Path`: the error returned by `build()`, by default `Box<dyn Error>`.
///   This must be a path, so use a type alias for types like `&'static str`.
/// - `builder_name = "Name"`: the name of the builder, by default `FooBuilder`.
/// - `panic_on_error`: `build()` returns the struct directly, and panics if validation fails.
/// - `serde`: implement `serde::Deserialize` for the struct by going through the builder,
///   so that validation cannot be bypassed. Cannot be combined with both
///   `validator` and `panic_on_error`, since bad input would then cause a panic.
///
/// - `const_fn`: make `build()` a `const fn`, so that an invalid constant is a compile error.
///   The validator must be a `const fn` returning exactly `error_type`,
///   or a `&str` error when combined with `panic_on_error`.
///   The fields cannot have destructors, which excludes types like `String`.
///
/// Attributes below this one, including derives, are also applied to the builder.
/// When using `serde`, a `Deserialize` derive is not needed; if there is one,
/// it must be below this attribute.
///
/// Private fields only protect the struct from code outside its module:
/// code in the same module can still construct it without validation.
#[proc_macro_attribute]
pub fn static_builder(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr_args = match NestedMeta::parse_meta_list(attr.into()) {
        Ok(v) => v,
        Err(e) => {
            return TokenStream::from(Error::from(e).write_errors());
        }
    };

    let args = match MacroArgs::from_list(&attr_args) {
        Ok(v) => v,
        Err(e) => {
            return TokenStream::from(e.write_errors());
        }
    };

    if args.serde.is_present() && args.panic_on_error.is_present() && args.validator.is_some() {
        return syn::Error::new(
            args.serde.span(),
            "`serde` cannot be combined with `validator` and `panic_on_error`: \
             deserializing invalid input would panic instead of returning an error",
        )
        .into_compile_error()
        .into();
    }

    // parse the item as a struct definition
    let mut target = syn::parse_macro_input!(item as syn::ItemStruct);

    let builder_ident = match args.builder_name {
        Some(name) => syn::Ident::new(&name, target.ident.span()),
        None => syn::Ident::new(&format!("{}Builder", target.ident), target.ident.span()),
    };

    if args.serde.is_present() && !derives_deserialize(&target.attrs) {
        // Added before cloning, so that both structs get it,
        // and at the start, since it must precede any `#[serde(...)]` attributes
        target
            .attrs
            .insert(0, parse_quote!(#[derive(::serde::Deserialize)]));
    }

    // The builder is the same struct, but with all fields public
    let mut builder = target.clone();
    builder.ident = builder_ident;
    for field in builder.fields.iter_mut() {
        field.vis = Visibility::Public(Default::default());
    }

    if args.serde.is_present() {
        let builder_ident = &builder.ident;
        let (_, ty_generics, _) = builder.generics.split_for_impl();
        let builder_type = quote!(#builder_ident #ty_generics).to_string();
        target
            .attrs
            .push(parse_quote!(#[serde(try_from = #builder_type)]));
    }

    let error_type = args
        .error_type
        .unwrap_or_else(|| parse_quote!(::std::boxed::Box<dyn ::std::error::Error>));

    let impls = generate_impls(
        &builder.ident,
        &target,
        args.validator,
        error_type,
        args.panic_on_error.is_present(),
        args.const_fn.is_present(),
    );

    quote! {
        #target
        #builder
        #impls
    }
    .into()
}

/// Whether one of the attributes is a `#[derive(...)]` that includes `Deserialize`.
fn derives_deserialize(attrs: &[Attribute]) -> bool {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("derive"))
        .filter_map(|attr| {
            attr.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
                .ok()
        })
        .flatten()
        .any(|path| {
            path.segments
                .last()
                .is_some_and(|segment| segment.ident == "Deserialize")
        })
}

/// Generate the `build()` method and the matching `From` or `TryFrom` impl.
fn generate_impls(
    builder_ident: &syn::Ident,
    target: &syn::ItemStruct,
    validator: Option<syn::ExprPath>,
    error_type: syn::Path,
    panic_on_error: bool,
    const_fn: bool,
) -> proc_macro2::TokenStream {
    let target_ident = &target.ident;
    let (impl_generics, ty_generics, where_clause) = target.generics.split_for_impl();

    // Trivially move all fields to a new struct
    let move_block = match &target.fields {
        Fields::Named(fields) => {
            let moves = fields.named.iter().map(|field| {
                let name = &field.ident;
                quote!(#name: self.#name)
            });
            quote!(#target_ident { #(#moves),* })
        }
        Fields::Unnamed(fields) => {
            let indices = (0..fields.unnamed.len()).map(Index::from);
            quote!(#target_ident ( #(self.#indices),* ))
        }
        Fields::Unit => target_ident.to_token_stream(),
    };

    // Comments inside `quote!` are not interpolated, so build the docs as strings
    let summary = format!("Converts this builder into a [`{target_ident}`].");
    let details = match (&validator, panic_on_error) {
        (None, false) => {
            "This does not perform any validation, so it always returns `Ok`.\n\
             If this is not desired, use the `panic_on_error` flag in the `static_builder` macro.\n\
             However, note that doing this means that adding validation in the future \
             will be a breaking change."
        }
        (None, true) => {
            "This does not perform any validation, and always returns the target struct.\n\
             In the future, validation could be added, and this might panic when it fails."
        }
        (Some(_), false) => {
            "This validates the builder's fields, and returns an error if the validation fails."
        }
        (Some(_), true) => {
            "# Panics\n\nThis validates the builder's fields, and panics if the validation fails."
        }
    };
    let docs = quote! {
        #[doc = #summary]
        #[doc = ""]
        #[doc = #details]
    };

    let constness = const_fn.then(|| quote!(const));

    if panic_on_error {
        let message = format!("validation for type {target_ident} failed");
        let validate = validator.map(|validator| {
            if const_fn {
                // `expect` is not const, and const panics can only display a `&str`
                quote! {
                    if let ::core::result::Result::Err(error) = #validator(&self) {
                        ::core::panic!("{}", error);
                    }
                }
            } else {
                quote!((#validator)(&self).expect(#message);)
            }
        });
        quote! {
            impl #impl_generics #builder_ident #ty_generics #where_clause {
                #docs
                pub #constness fn build(self) -> #target_ident #ty_generics {
                    #validate
                    #move_block
                }
            }

            impl #impl_generics ::core::convert::From<#builder_ident #ty_generics>
                for #target_ident #ty_generics #where_clause
            {
                fn from(value: #builder_ident #ty_generics) -> Self {
                    value.build()
                }
            }
        }
    } else {
        let validate = validator.map(|validator| {
            if const_fn {
                // `?` is not const, because it converts the error
                quote! {
                    if let ::core::result::Result::Err(error) = #validator(&self) {
                        return ::core::result::Result::Err(error);
                    }
                }
            } else {
                quote!((#validator)(&self)?;)
            }
        });
        quote! {
            impl #impl_generics #builder_ident #ty_generics #where_clause {
                #docs
                pub #constness fn build(self) -> ::core::result::Result<#target_ident #ty_generics, #error_type> {
                    #validate
                    ::core::result::Result::Ok(#move_block)
                }
            }

            impl #impl_generics ::core::convert::TryFrom<#builder_ident #ty_generics>
                for #target_ident #ty_generics #where_clause
            {
                type Error = #error_type;
                fn try_from(value: #builder_ident #ty_generics) -> ::core::result::Result<Self, #error_type> {
                    value.build()
                }
            }
        }
    }
}
