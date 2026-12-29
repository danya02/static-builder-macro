//! Generation of the `build()` method and the matching conversion trait.

use crate::validation::{Check, Mode};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{Fields, Ident, Index, ItemStruct, Path};

/// Generate the `build()` method and the matching `From` or `TryFrom` impl.
pub fn generate_impls(
    builder_ident: &Ident,
    target: &ItemStruct,
    checks: &[Check],
    error_type: &Path,
    mode: Mode,
) -> TokenStream {
    let target_ident = &target.ident;
    let (impl_generics, ty_generics, where_clause) = target.generics.split_for_impl();

    let docs = build_docs(target_ident, checks, mode);
    let constness = mode.const_fn.then(|| quote!(const));
    let validate = checks.iter().map(|check| check.to_statement(mode));
    let value = move_fields(target);

    let (return_type, value) = if mode.panic_on_error {
        (quote!(#target_ident #ty_generics), value)
    } else {
        (
            quote!(::core::result::Result<#target_ident #ty_generics, #error_type>),
            quote!(::core::result::Result::Ok(#value)),
        )
    };

    let conversion = if mode.panic_on_error {
        quote! {
            impl #impl_generics ::core::convert::From<#builder_ident #ty_generics>
                for #target_ident #ty_generics #where_clause
            {
                fn from(value: #builder_ident #ty_generics) -> Self {
                    value.build()
                }
            }
        }
    } else {
        quote! {
            impl #impl_generics ::core::convert::TryFrom<#builder_ident #ty_generics>
                for #target_ident #ty_generics #where_clause
            {
                type Error = #error_type;
                fn try_from(value: #builder_ident #ty_generics) -> #return_type {
                    value.build()
                }
            }
        }
    };

    quote! {
        impl #impl_generics #builder_ident #ty_generics #where_clause {
            #docs
            pub #constness fn build(self) -> #return_type {
                #(#validate)*
                #value
            }
        }

        #conversion
    }
}

/// An expression that moves all fields from `self` to the target struct.
fn move_fields(target: &ItemStruct) -> TokenStream {
    let target_ident = &target.ident;
    match &target.fields {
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
    }
}

/// Documentation for the `build()` method.
fn build_docs(target_ident: &Ident, checks: &[Check], mode: Mode) -> TokenStream {
    // Comments inside `quote!` are not interpolated, so build the docs as strings
    let summary = format!("Converts this builder into a [`{target_ident}`].");
    let details = match (checks.is_empty(), mode.panic_on_error) {
        (true, false) => {
            "This does not perform any validation, so it always returns `Ok`.\n\
             If this is not desired, use the `panic_on_error` flag in the `static_builder` macro.\n\
             However, note that doing this means that adding validation in the future \
             will be a breaking change."
        }
        (true, true) => {
            "This does not perform any validation, and always returns the target struct.\n\
             In the future, validation could be added, and this might panic when it fails."
        }
        (false, false) => {
            "This validates the builder's fields, and returns an error if the validation fails."
        }
        (false, true) => {
            "# Panics\n\nThis validates the builder's fields, and panics if the validation fails."
        }
    };
    quote! {
        #[doc = #summary]
        #[doc = ""]
        #[doc = #details]
    }
}
