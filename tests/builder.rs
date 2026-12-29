use static_builder::static_builder;

#[static_builder]
#[derive(Debug, PartialEq)]
pub struct Unit;

#[static_builder(validator = validate_range, error_type = String)]
#[derive(Debug, PartialEq)]
pub struct Range<T: PartialOrd>
where
    T: Copy,
{
    lo: T,
    hi: T,
}

fn validate_range<T: PartialOrd + Copy>(it: &RangeBuilder<T>) -> Result<(), String> {
    if it.lo <= it.hi {
        Ok(())
    } else {
        Err("lo > hi".to_owned())
    }
}

#[static_builder(panic_on_error)]
#[derive(Debug, PartialEq)]
pub struct Borrowed<'a, T, const N: usize>(&'a str, [T; N]);

#[static_builder(validator = always_fails, panic_on_error, builder_name = "Custom")]
pub struct Panics {
    _a: i32,
}

fn always_fails(_: &Custom) -> Result<(), String> {
    Err("no".to_owned())
}

#[static_builder]
#[derive(Debug, PartialEq)]
pub struct Unvalidated {
    a: i32,
}

#[test]
fn unit_struct() {
    assert_eq!(UnitBuilder.build().unwrap(), Unit);
}

#[test]
fn generic_struct_is_validated() {
    assert_eq!(
        RangeBuilder { lo: 1, hi: 2 }.build(),
        Ok(Range { lo: 1, hi: 2 })
    );
    assert_eq!(
        RangeBuilder { lo: 2.0, hi: 1.0 }.build(),
        Err("lo > hi".to_owned())
    );
    assert!(Range::try_from(RangeBuilder { lo: 2, hi: 1 }).is_err());
}

#[test]
fn lifetimes_and_const_generics() {
    let expected = Borrowed("x", [1, 2]);
    assert_eq!(BorrowedBuilder("x", [1, 2]).build(), expected);
    assert_eq!(Borrowed::from(BorrowedBuilder("x", [1, 2])), expected);
}

#[test]
#[should_panic(expected = "validation for type Panics failed")]
fn panic_on_error() {
    Custom { _a: 1 }.build();
}

#[test]
fn try_from_without_validator() {
    let built: Result<Unvalidated, _> = UnvalidatedBuilder { a: 1 }.try_into();
    assert_eq!(built.unwrap(), Unvalidated { a: 1 });
}
