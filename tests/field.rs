use static_builder::static_builder;

#[derive(Debug, PartialEq)]
pub enum Error {
    Name(String),
    First(&'static str),
    Second(&'static str),
    Order,
}

impl From<String> for Error {
    fn from(error: String) -> Self {
        Self::Name(error)
    }
}

/// Takes a `&str`, but is used on a `String`.
fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        Err("empty".to_owned())
    } else {
        Ok(())
    }
}

const fn validate_port(port: &u16) -> Result<(), &'static str> {
    if *port == 0 { Err("zero") } else { Ok(()) }
}

#[static_builder(validator = validate_order, error_type = Error, serde)]
#[derive(Debug, PartialEq)]
pub struct Server {
    #[builder(validator = validate_name)]
    name: String,
    #[builder(validator = validate_port, map_err = Error::First)]
    first: u16,
    #[serde(default)]
    #[builder(validator = validate_port, map_err = Error::Second)]
    second: u16,
}

fn validate_order(it: &ServerBuilder) -> Result<(), Error> {
    assert!(it.first != 0 && it.second != 0, "fields are checked first");
    if it.first < it.second {
        Ok(())
    } else {
        Err(Error::Order)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

fn server(name: &str, first: u16, second: u16) -> Result<Server, Error> {
    ServerBuilder {
        name: name.to_owned(),
        first,
        second,
    }
    .build()
}

#[test]
fn checks_run_in_order() {
    assert!(server("x", 1, 2).is_ok());
    assert_eq!(server("", 0, 0), Err(Error::Name("empty".to_owned())));
    assert_eq!(server("x", 0, 0), Err(Error::First("zero")));
    assert_eq!(server("x", 1, 0), Err(Error::Second("zero")));
    assert_eq!(server("x", 2, 1), Err(Error::Order));
}

#[test]
fn serde_runs_field_checks() {
    let error = serde_json::from_str::<Server>(r#"{"name":"x","first":1}"#).unwrap_err();
    assert!(error.to_string().contains("Second"), "{error}");
}

fn non_empty<T>(items: &[T]) -> Result<(), String> {
    if items.is_empty() {
        Err("empty".to_owned())
    } else {
        Ok(())
    }
}

#[static_builder(panic_on_error)]
pub struct Tuple<T>(i32, #[builder(validator = non_empty)] Vec<T>);

#[test]
#[should_panic(expected = "validation for field `1` failed: \"empty\"")]
fn tuple_field_panics() {
    let built = TupleBuilder(1, vec![2]).build();
    assert_eq!((built.0, built.1.len()), (1, 1));
    TupleBuilder(1, Vec::<i32>::new()).build();
}

const fn describe(_: &'static str) -> &'static str {
    "the port is zero"
}

#[static_builder(error_type = Error, const_fn)]
#[derive(Debug, PartialEq)]
pub struct ConstResult(#[builder(validator = validate_port, map_err = Error::First)] u16);

#[static_builder(panic_on_error, const_fn)]
#[derive(Debug, PartialEq)]
pub struct ConstPanic(#[builder(validator = validate_port, map_err = describe)] u16);

const INVALID: Result<ConstResult, Error> = ConstResultBuilder(0).build();
const VALID: ConstPanic = ConstPanicBuilder(1).build();

#[test]
fn const_fields() {
    assert_eq!(INVALID, Err(Error::First("zero")));
    assert_eq!(VALID, ConstPanic(1));
}

#[test]
#[should_panic(expected = "the port is zero")]
fn const_panic_maps_error() {
    ConstPanicBuilder(std::hint::black_box(0)).build();
}
