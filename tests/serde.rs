use serde::{Deserialize, Serialize};
use static_builder::static_builder;

#[static_builder(validator = validate_range, error_type = String, serde)]
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub struct Range {
    #[serde(default)]
    lo: i32,
    hi: i32,
}

fn validate_range(it: &RangeBuilder) -> Result<(), String> {
    if it.lo <= it.hi {
        Ok(())
    } else {
        Err("lo > hi".to_owned())
    }
}

/// An explicit derive is allowed, and is still validated.
#[static_builder(validator = validate_even, serde)]
#[derive(Debug, Deserialize)]
pub struct Even(i32);

fn validate_even(it: &EvenBuilder) -> Result<(), Box<dyn std::error::Error>> {
    if it.0 % 2 == 0 {
        Ok(())
    } else {
        Err("odd".into())
    }
}

#[static_builder(validator = validate_named, error_type = String, serde)]
#[derive(Debug, PartialEq)]
pub struct Named<'a, T> {
    name: &'a str,
    value: T,
}

fn validate_named<T>(it: &NamedBuilder<'_, T>) -> Result<(), String> {
    if it.name.is_empty() {
        Err("empty name".to_owned())
    } else {
        Ok(())
    }
}

#[static_builder(panic_on_error, serde)]
#[derive(Debug, PartialEq)]
pub struct Infallible {
    a: i32,
}

/// The only derive that knows about `#[serde(...)]` is the one added by the macro.
#[static_builder(serde)]
#[derive(Debug)]
#[serde(deny_unknown_fields)]
pub struct Strict {
    #[serde(default)]
    a: i32,
}

#[test]
fn attributes_without_other_serde_derives() {
    assert_eq!(serde_json::from_str::<Strict>("{}").unwrap().a, 0);
    assert!(serde_json::from_str::<Strict>(r#"{"b":1}"#).is_err());
}

#[test]
fn valid_input_and_field_attributes() {
    let range: Range = serde_json::from_str(r#"{"HI":1}"#).unwrap();
    assert_eq!(range, Range { lo: 0, hi: 1 });
    assert_eq!(serde_json::to_string(&range).unwrap(), r#"{"LO":0,"HI":1}"#);
}

#[test]
fn invalid_input_is_rejected() {
    let err = serde_json::from_str::<Range>(r#"{"LO":9,"HI":1}"#).unwrap_err();
    assert!(err.to_string().contains("lo > hi"), "{err}");
}

#[test]
fn explicit_derive_is_validated() {
    assert_eq!(serde_json::from_str::<Even>("2").unwrap().0, 2);
    let err = serde_json::from_str::<Even>("3").unwrap_err();
    assert!(err.to_string().contains("odd"), "{err}");
}

#[test]
fn generic_and_borrowed() {
    let named: Named<Vec<i32>> = serde_json::from_str(r#"{"name":"x","value":[1]}"#).unwrap();
    assert_eq!(
        named,
        Named {
            name: "x",
            value: vec![1]
        }
    );
    assert!(serde_json::from_str::<Named<i32>>(r#"{"name":"","value":1}"#).is_err());
}

#[test]
fn panic_on_error_without_validator() {
    let value: Infallible = serde_json::from_str(r#"{"a":1}"#).unwrap();
    assert_eq!(value, Infallible { a: 1 });
}
