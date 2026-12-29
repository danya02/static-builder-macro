use darling::{Error, FromMeta, ast::NestedMeta};
use proc_macro::{self, TokenStream};
use quote::{ToTokens, quote};
use syn::{Fields, Index, Visibility, parse_quote};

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
}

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
    // parse the item as a struct definition
    let struct_data = syn::parse_macro_input!(item as syn::ItemStruct);

    // Create a new struct with a name that ends with _Builder
    let mut builder = struct_data.clone();

    builder.ident = match args.builder_name {
        Some(name) => syn::Ident::new(&name, struct_data.ident.span()),
        None => syn::Ident::new(
            &format!("{}Builder", struct_data.ident),
            struct_data.ident.span(),
        ),
    };

    builder.fields = match struct_data.fields {
        Fields::Named(ref fields_named) => Fields::Named({
            let mut new_fields = fields_named.clone();
            new_fields
                .named
                .iter_mut()
                .for_each(|field| field.vis = Visibility::Public(Default::default()));
            new_fields
        }),
        Fields::Unnamed(ref fields_unnamed) => Fields::Unnamed({
            let mut new_fields = fields_unnamed.clone();
            new_fields
                .unnamed
                .iter_mut()
                .for_each(|field| field.vis = Visibility::Public(Default::default()));
            new_fields
        }),
        Fields::Unit => Fields::Unit,
    };

    // Builder now has all public fields

    let default_error_type: syn::Path = parse_quote!(::std::boxed::Box<dyn ::std::error::Error>);

    // Add a build method
    let builder_ident = builder.ident.clone();
    let target_ident = struct_data.ident.clone();
    let validator = args.validator;
    let validator_error_type = args
        .error_type
        // .map(|e| e.into_token_stream())
        .unwrap_or(default_error_type);

    let builder_fn = generate_builder(
        builder_ident,
        target_ident,
        struct_data.fields.clone(),
        validator,
        validator_error_type,
        args.panic_on_error.is_present(),
    );

    let items: [TokenStream; 3] = [
        struct_data.into_token_stream().into(),
        builder.into_token_stream().into(),
        builder_fn.into(),
    ];

    items.into_iter().collect()
}

fn generate_builder(
    builder_ident: syn::Ident,
    target_ident: syn::Ident,
    fields: Fields,
    validator: Option<syn::ExprPath>,
    validator_error_type: syn::Path,
    panic_on_error: bool,
) -> TokenStream {
    let builder_ident = builder_ident.to_token_stream();
    let target_ident = target_ident.to_token_stream();

    // Trivially move all fields to a new struct
    let move_block = match fields {
        Fields::Named(ref fields_named) => {
            let fields_named = fields_named.named.clone();
            let fields_assoc = fields_named.iter().map(|v| {
                let name = v.ident.clone();
                quote!(#name: self. #name)
            });
            quote! {
                #target_ident {
                    #(#fields_assoc),*
                }
            }
        }
        Fields::Unnamed(ref fields_unnamed) => {
            let fields_unnamed = fields_unnamed.unnamed.clone();
            let fields_unnamed = fields_unnamed.iter().enumerate().map(|(idx, _v)| {
                let idx = Index::from(idx);
                quote!(self. #idx)
            });
            quote! {
                #target_ident (
                    #(#fields_unnamed),*
                )
            }
        }
        Fields::Unit => quote! { #builder_ident },
    };

    let builder_fn = match (validator, panic_on_error) {
        (None, false) => {
            // trivial case: no validation, result
            quote! {
                impl #builder_ident {
                    /// Auto-generated builder function for #target_ident,
                    /// created using the `static_builder` macro.
                    ///
                    /// This particular one does not perform any validation,
                    /// so it will always return Ok.
                    /// If this is not desired, use the `panic_on_error` flag in the `static_builder` macro.
                    /// However, note that doing this means that adding validation in the future will be a breaking change.
                    pub fn build(self) -> ::core::result::Result<#target_ident, #validator_error_type> {
                        ::core::result::Result::Ok(#move_block)
                    }
                }
            }
        }
        (None, true) => {
            // trivial case: no validation, panic (therefore, just return the move-block)
            quote! {
                impl #builder_ident {
                    /// Auto-generated builder function for #target_ident,
                    /// created using the `static_builder` macro.
                    ///
                    /// This particular one does not perform any validation,
                    /// and always returns the target struct.
                    /// In the future, validation could be added to this function,
                    /// and it might panic when the validation fails.
                    pub fn build(self) -> #target_ident {
                        #move_block
                    }
                }

                impl ::std::convert::From<#builder_ident> for #target_ident {
                    fn from(value: #builder_ident) -> #target_ident {
                        value.build()
                    }
                }
            }
        }
        (Some(validator), false) => {
            // validation, result
            quote! {
                impl #builder_ident {
                    /// Auto-generated builder function for #target_ident,
                    /// created using the `static_builder` macro.
                    ///
                    /// This particular one performs some validation on the builder's fields.
                    /// If the validation fails, an error is returned.
                    pub fn build(self) -> ::core::result::Result<#target_ident, #validator_error_type> {
                        (#validator)(&self)?;
                        ::core::result::Result::Ok(#move_block)
                    }
                }

                impl ::std::convert::TryFrom<#builder_ident> for #target_ident {
                    type Error = #validator_error_type;
                    fn try_from(value: #builder_ident) -> ::core::result::Result<#target_ident, #validator_error_type> {
                        value.build()
                    }
                }
            }
        }
        (Some(validator), true) => {
            // validation, panic
            quote! {
                impl #builder_ident {
                    /// Auto-generated builder function for #target_ident,
                    /// created using the `static_builder` macro.
                    ///
                    /// This particular one performs some validation on the builder's fields.
                    /// If the validation fails, it will panic.
                    pub fn build(self) -> #target_ident {
                        (#validator)(&self).expect(concat!("validation for type ", stringify!(#target_ident), " failed"));
                        #move_block
                    }
                }

                impl ::std::convert::From<#builder_ident> for #target_ident {
                    fn from(value: #builder_ident) -> #target_ident {
                        value.build()
                    }
                }
            }
        }
    };

    builder_fn.into()
}
