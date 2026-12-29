mod args;
mod build;
mod derives;
mod expand;
mod validation;

use args::MacroArgs;
use proc_macro::TokenStream;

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
    let item = syn::parse_macro_input!(item as syn::ItemStruct);

    MacroArgs::parse(attr.into())
        .and_then(|args| expand::expand(args, item))
        .unwrap_or_else(|error| error.write_errors())
        .into()
}
