use static_builder::static_builder;

#[static_builder(validator = validate_range, panic_on_error, const_fn)]
pub struct Range {
    lo: i32,
    hi: i32,
}

const fn validate_range(it: &RangeBuilder) -> Result<(), &'static str> {
    if it.lo <= it.hi { Ok(()) } else { Err("lo > hi") }
}

const RANGE: Range = RangeBuilder { lo: 9, hi: 1 }.build();

fn main() {
    let _ = RANGE;
}
