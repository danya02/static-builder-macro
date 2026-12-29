//! Parsing of the arguments to `#[static_builder(...)]`.

use darling::{FromMeta, ast::NestedMeta};
use proc_macro2::TokenStream;

#[derive(Debug, FromMeta)]
pub struct MacroArgs {
    /// Validation function for this struct
    pub validator: Option<syn::ExprPath>,

    /// Name for the new struct, by default FooBuilder for struct Foo.
    pub builder_name: Option<String>,

    /// Type for the error variant returned by the validation function.
    /// By default `Box<dyn Error>`
    pub error_type: Option<syn::Path>,

    /// If true, then the `build()` method will return `T` and panic if the validation function returns an error.
    /// Also, the builder type will implement `Into<T>`.
    /// Otherwise, the `build()` method will return `Result<T, E>`,
    /// and the builder type will implement `TryInto<T>`.
    pub panic_on_error: darling::util::Flag,

    /// If true, `T` implements `serde::Deserialize` by deserializing the builder
    /// and then converting it, so that deserialized values are always validated.
    /// Requires the calling crate to depend on `serde` with the `derive` feature.
    pub serde: darling::util::Flag,

    /// If true, `build()` is a `const fn`, so constants can be validated at compile time.
    pub const_fn: darling::util::Flag,

    /// Derives that are allowed even though they create `T` without validating it.
    #[darling(default)]
    pub allow_unvalidated: darling::util::PathList,
}

impl MacroArgs {
    pub fn parse(attr: TokenStream) -> darling::Result<Self> {
        Self::from_list(&NestedMeta::parse_meta_list(attr)?)
    }
}
