//! Inspection of the `#[derive(...)]` attributes on the struct.

use darling::{Error, util::PathList};
use syn::{Attribute, ItemStruct, Path, Token, punctuated::Punctuated};

/// Reject derives that would create the struct without validating it,
/// unless they are listed in `allowed`.
///
/// `validated_serde` is whether `Deserialize` goes through the builder.
pub fn check_unvalidated(
    target: &ItemStruct,
    has_validator: bool,
    validated_serde: bool,
    allowed: &PathList,
) -> darling::Result<()> {
    let mut errors = Error::accumulator();

    for path in allowed.iter() {
        if path.is_ident("Deserialize") && validated_serde {
            errors.push(
                Error::custom(
                    "`serde` already validates when deserializing, so this has no effect",
                )
                .with_span(path),
            );
        } else if !path.is_ident("Default") && !path.is_ident("Deserialize") {
            errors.push(
                Error::custom("only `Default` and `Deserialize` are supported here")
                    .with_span(path),
            );
        }
    }

    let mut check = |name: &str, advice: &str| {
        let is_allowed = allowed.iter().any(|path| path.is_ident(name));
        if let Some(path) = find_derive(&target.attrs, name).filter(|_| !is_allowed) {
            let message = format!(
                "deriving `{name}` would create `{}` without validating it\n\
                 help: {advice}\n\
                 help: if it always produces valid values, add `allow_unvalidated({name})`",
                target.ident
            );
            errors.push(Error::custom(message).with_span(&path));
        }
    };

    if has_validator {
        check(
            "Default",
            "implement `Default` by hand, for example by returning a constant \
             that is validated at compile time using `const_fn`",
        );
        if !validated_serde {
            check(
                "Deserialize",
                "add the `serde` flag to validate when deserializing",
            );
        }
    }

    errors.finish()
}

/// Find a derive of a trait by the last segment of its path,
/// so that both `Deserialize` and `serde::Deserialize` are found.
///
/// Derives placed above `#[static_builder]` are not visible to the macro.
pub fn find_derive(attrs: &[Attribute], name: &str) -> Option<Path> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("derive"))
        .filter_map(|attr| {
            attr.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)
                .ok()
        })
        .flatten()
        .find(|path| {
            path.segments
                .last()
                .is_some_and(|segment| segment.ident == name)
        })
}
