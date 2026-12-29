//! Handling of the `#[builder(...)]` attributes on fields.

use crate::validation::Check;
use darling::{Error, FromAttributes};
use quote::quote;
use syn::{ExprPath, Fields, Index};

#[derive(FromAttributes)]
#[darling(attributes(builder))]
struct FieldArgs {
    /// Validation function for this field
    validator: Option<ExprPath>,

    /// Function or enum variant to apply to the validation error
    map_err: Option<ExprPath>,
}

/// Remove the `#[builder(...)]` attributes from the fields,
/// and return the validators they specify in declaration order.
pub fn take_checks(fields: &mut Fields) -> darling::Result<Vec<Check>> {
    let mut checks = Vec::new();
    let mut errors = Error::accumulator();

    for (index, field) in fields.iter_mut().enumerate() {
        let Some(args) = errors.handle(FieldArgs::from_attributes(&field.attrs)) else {
            continue;
        };
        field.attrs.retain(|attr| !attr.path().is_ident("builder"));

        let (argument, name) = match &field.ident {
            Some(ident) => (quote!(&self.#ident), ident.to_string()),
            None => {
                let index = Index::from(index);
                (quote!(&self.#index), index.index.to_string())
            }
        };

        match (args.validator, args.map_err) {
            (Some(validator), map_err) => checks.push(Check {
                validator,
                argument,
                map_err,
                subject: format!("field `{name}`"),
            }),
            (None, Some(map_err)) => errors.push(
                Error::custom("`map_err` has no effect without `validator`").with_span(&map_err),
            ),
            (None, None) => {}
        }
    }

    errors.finish_with(checks)
}
