use serde::Deserialize;
use static_builder::static_builder;

fn fail<T>(_: &T) -> Result<(), String> {
    Err("invalid".to_owned())
}

#[static_builder(
    validator = fail,
    error_type = String,
    allow_unvalidated(Default, Deserialize)
)]
#[derive(Debug, Default, PartialEq, Deserialize)]
pub struct Allowed {
    a: i32,
}

#[test]
fn allowed_derives_skip_validation() {
    assert_eq!(Allowed::default(), Allowed { a: 0 });
    let parsed: Allowed = serde_json::from_str(r#"{"a":1}"#).unwrap();
    assert_eq!(parsed, Allowed { a: 1 });
    assert!(AllowedBuilder::default().build().is_err());
}

/// Nothing can be bypassed if there is no validator.
#[static_builder]
#[derive(Debug, Default, PartialEq, Deserialize)]
pub struct NoValidator {
    a: i32,
}

#[test]
fn derives_without_validator() {
    let parsed: NoValidator = serde_json::from_str(r#"{"a":0}"#).unwrap();
    assert_eq!(parsed, NoValidator::default());
}

#[static_builder(validator = fail, error_type = String)]
#[derive(Debug, PartialEq)]
pub struct Manual {
    a: i32,
}

impl Default for Manual {
    fn default() -> Self {
        Self { a: 1 }
    }
}

#[test]
fn manual_default() {
    assert_eq!(Manual::default(), Manual { a: 1 });
}
