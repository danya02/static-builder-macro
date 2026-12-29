//! Inspection of the `#[derive(...)]` attributes on the struct.

use syn::{Attribute, Path, Token, punctuated::Punctuated};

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
