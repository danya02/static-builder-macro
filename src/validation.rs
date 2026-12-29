//! Generation of the statements that run validators inside `build()`.

use proc_macro2::TokenStream;
use quote::quote;
use syn::ExprPath;

/// How `build()` reports errors.
#[derive(Clone, Copy)]
pub struct Mode {
    pub panic_on_error: bool,
    pub const_fn: bool,
}

/// A validator, and what to run it on.
pub struct Check {
    pub validator: ExprPath,
    /// Expression for the reference passed to the validator.
    pub argument: TokenStream,
    /// Function to apply to the error, if any.
    pub map_err: Option<ExprPath>,
    /// What is being validated, for panic messages.
    pub subject: String,
}

impl Check {
    /// Generate a statement that leaves `build()` if the validation fails.
    pub fn to_statement(&self, mode: Mode) -> TokenStream {
        let Self {
            validator,
            argument,
            map_err,
            subject,
        } = self;
        let result = quote!(#validator(#argument));
        let mapped = match map_err {
            Some(map_err) => quote!(#result.map_err(#map_err)),
            None => result.clone(),
        };
        // `Result::map_err` is not const, so in that case call the function directly
        let error = match map_err {
            Some(map_err) => quote!(#map_err(error)),
            None => quote!(error),
        };

        match (mode.panic_on_error, mode.const_fn) {
            (false, false) => {
                quote!(#mapped?;)
            }
            // `?` is not const, because it converts the error
            (false, true) => quote! {
                if let ::core::result::Result::Err(error) = #result {
                    return ::core::result::Result::Err(#error);
                }
            },
            (true, false) => {
                let message = format!("validation for {subject} failed");
                quote!(#mapped.expect(#message);)
            }
            // `expect` is not const, and const panics can only display a `&str`
            (true, true) => quote! {
                if let ::core::result::Result::Err(error) = #result {
                    ::core::panic!("{}", #error);
                }
            },
        }
    }
}
