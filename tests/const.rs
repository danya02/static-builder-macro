use static_builder::static_builder;

#[static_builder(validator = validate_range, panic_on_error, const_fn)]
#[derive(Debug, PartialEq)]
pub struct Range {
    lo: i32,
    hi: i32,
}

const fn validate_range(it: &RangeBuilder) -> Result<(), &'static str> {
    if it.lo <= it.hi {
        Ok(())
    } else {
        Err("lo > hi")
    }
}

#[derive(Debug, PartialEq)]
pub struct IsZero;

#[static_builder(validator = validate_non_zero, error_type = IsZero, const_fn)]
#[derive(Debug, PartialEq)]
pub struct NonZero<'a, T: Copy>(u32, &'a str, T);

const fn validate_non_zero<T: Copy>(it: &NonZeroBuilder<'_, T>) -> Result<(), IsZero> {
    if it.0 == 0 { Err(IsZero) } else { Ok(()) }
}

const RANGE: Range = RangeBuilder { lo: 1, hi: 2 }.build();
const NON_ZERO: Result<NonZero<u8>, IsZero> = NonZeroBuilder(1, "x", 2).build();
const ZERO: Result<NonZero<u8>, IsZero> = NonZeroBuilder(0, "x", 2).build();

#[test]
fn constants() {
    assert_eq!(RANGE, Range { lo: 1, hi: 2 });
    assert_eq!(NON_ZERO, Ok(NonZero(1, "x", 2)));
    assert_eq!(ZERO, Err(IsZero));
}

#[test]
#[should_panic(expected = "lo > hi")]
fn still_works_at_runtime() {
    let hi = std::hint::black_box(1);
    RangeBuilder { lo: 2, hi }.build();
}
