//! Scenario: a struct with a few required fields and several optional ones.
//!
//! The builder is an ordinary struct, so `..` works to fill in the rest.
//! Provide the defaults from a function that takes the required fields,
//! so that those can't be forgotten.
//!
//! Don't derive `Default` below `#[static_builder]`: it would also apply to
//! the target struct, letting callers create one without validation.
//!
//! Run with `cargo run --example optional_fields`.

mod request {
    use static_builder::static_builder;

    #[static_builder(validator = validate, error_type = String)]
    #[derive(Debug, Clone, PartialEq)]
    pub struct Request {
        url: String,
        retries: u32,
        timeout_ms: u32,
        total_timeout_ms: u32,
    }

    impl RequestBuilder {
        /// The defaults for everything except the required `url`.
        pub fn new(url: impl Into<String>) -> Self {
            Self {
                url: url.into(),
                retries: 3,
                timeout_ms: 1_000,
                total_timeout_ms: 10_000,
            }
        }
    }

    impl From<Request> for RequestBuilder {
        /// Going back to the builder allows changing a value and validating it again.
        fn from(it: Request) -> Self {
            Self {
                url: it.url,
                retries: it.retries,
                timeout_ms: it.timeout_ms,
                total_timeout_ms: it.total_timeout_ms,
            }
        }
    }

    fn validate(it: &RequestBuilder) -> Result<(), String> {
        let attempts = u64::from(it.retries) + 1;
        if attempts * u64::from(it.timeout_ms) > u64::from(it.total_timeout_ms) {
            return Err("the retries don't fit in the total timeout".to_owned());
        }
        Ok(())
    }
}

use request::RequestBuilder;

fn main() {
    let request = RequestBuilder {
        retries: 5,
        ..RequestBuilder::new("https://example.com")
    }
    .build()
    .unwrap();
    println!("built: {request:?}");

    // Changing an existing value has to go through validation again
    let result = RequestBuilder {
        timeout_ms: 5_000,
        ..request.into()
    }
    .build();
    println!("changed: {result:?}");
    assert!(result.is_err());
}
