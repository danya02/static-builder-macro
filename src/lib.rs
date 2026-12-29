mod args;
mod build;
mod derives;
mod expand;
mod field;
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
///   validation and `panic_on_error`, since bad input would then cause a panic.
/// - `const_fn`: make `build()` a `const fn`, so that an invalid constant is a compile error.
///   Validators must be `const fn`s returning exactly `error_type`,
///   or a `&str` error when combined with `panic_on_error`.
///   The fields cannot have destructors, which excludes types like `String`.
/// - `allow_unvalidated(Default, Deserialize)`: allow deriving these traits despite
///   having a validator. See below.
///
/// Fields can have their own validators, using `#[builder(...)]` on the field:
/// - `validator = path`: a `fn(&T) -> Result<(), E>` to run on the value of the field.
/// - `map_err = path`: a function or enum variant to apply to the error,
///   for example to tell apart two fields that use the same validator.
///
/// These run in declaration order, before the validator of the struct,
/// which can therefore rely on each field being valid. The first error is returned.
/// The requirements of `const_fn` also apply to them, after `map_err`.
///
/// Attributes below this one, including derives, are also applied to the builder.
/// When using `serde`, a `Deserialize` derive is not needed; if there is one,
/// it must be below this attribute.
///
/// If there is a validator, deriving `Default`, or `Deserialize` without `serde`,
/// is an error, because these would create the struct without running it.
/// This only detects derives below this attribute, not ones above it.
/// If you know that they always produce valid values, use `allow_unvalidated`.
/// Implementing the traits by hand is always allowed; for `Default`, consider returning
/// a constant made with `const_fn`, which is validated at compile time.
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
