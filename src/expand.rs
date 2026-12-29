//! Expansion of the whole macro: the target struct, its builder, and their impls.

use crate::{
    args::MacroArgs,
    build::generate_impls,
    derives::find_derive,
    validation::{Check, Mode},
};
use darling::Error;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, ItemStruct, Visibility, parse_quote};

pub fn expand(args: MacroArgs, mut target: ItemStruct) -> darling::Result<TokenStream> {
    let mode = Mode {
        panic_on_error: args.panic_on_error.is_present(),
        const_fn: args.const_fn.is_present(),
    };

    let checks: Vec<Check> = args
        .validator
        .map(|validator| Check {
            validator,
            argument: quote!(&self),
            subject: format!("type {}", target.ident),
        })
        .into_iter()
        .collect();

    if args.serde.is_present() && mode.panic_on_error && !checks.is_empty() {
        return Err(Error::custom(
            "`serde` cannot be combined with `validator` and `panic_on_error`: \
             deserializing invalid input would panic instead of returning an error",
        )
        .with_span(&args.serde.span()));
    }

    if args.serde.is_present() && find_derive(&target.attrs, "Deserialize").is_none() {
        // Added before creating the builder, so that both structs get it,
        // and at the start, since it must precede any `#[serde(...)]` attributes
        target
            .attrs
            .insert(0, parse_quote!(#[derive(::serde::Deserialize)]));
    }

    let builder = make_builder(&target, args.builder_name);
    let builder_ident = &builder.ident;

    if args.serde.is_present() {
        let (_, ty_generics, _) = builder.generics.split_for_impl();
        let builder_type = quote!(#builder_ident #ty_generics).to_string();
        target
            .attrs
            .push(parse_quote!(#[serde(try_from = #builder_type)]));
    }

    let error_type = args
        .error_type
        .unwrap_or_else(|| parse_quote!(::std::boxed::Box<dyn ::std::error::Error>));
    let impls = generate_impls(builder_ident, &target, &checks, &error_type, mode);

    Ok(quote! {
        #target
        #builder
        #impls
    })
}

/// The builder is the same struct, but with another name and all fields public.
fn make_builder(target: &ItemStruct, name: Option<String>) -> ItemStruct {
    let name = name.unwrap_or_else(|| format!("{}Builder", target.ident));

    let mut builder = target.clone();
    builder.ident = Ident::new(&name, target.ident.span());
    for field in builder.fields.iter_mut() {
        field.vis = Visibility::Public(Default::default());
    }
    builder
}
