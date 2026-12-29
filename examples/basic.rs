use static_builder::static_builder;

#[static_builder]
pub struct StructStyle {
    a: i32,
    b: i32,
}

#[static_builder]
pub struct TupleStyle(i32, i32);

#[static_builder(validator=validate_sum, error_type=i32)]
#[derive(Debug)]
pub struct TupleStyleWithSum(i32, i32);

fn validate_sum(it: &TupleStyleWithSumBuilder) -> Result<(), i32> {
    if it.0 + it.1 != 42 {
        return Err(42 - (it.0 + it.1));
    }
    Ok(())
}

#[static_builder(validator=validate_triangle, panic_on_error)]
#[derive(Debug)]
pub struct RightTriangle {
    side1: f32,
    side2: f32,
    hypotenuse: f32,
}

fn validate_triangle(it: &RightTriangleBuilder) -> Result<(), String> {
    let diff = it.side1.powi(2) + it.side2.powi(2) - it.hypotenuse.powi(2);

    // if close to zero, ok
    if diff.abs() < 0.0001 {
        return Ok(());
    }

    if diff < 0.0 {
        Err(format!(
            "the square of the hypotenuse is greater than the squares of the sides by {}",
            diff.abs()
        ))
    } else {
        Err(format!(
            "the square of the hypotenuse is less than the squares of the sides by {}",
            diff.abs()
        ))
    }
}

fn main() {
    let _s: StructStyle = StructStyleBuilder { a: 1, b: 2 }.build().unwrap();
    let _t: TupleStyle = TupleStyleBuilder(1, 2).build().unwrap();
    assert!(TupleStyleWithSumBuilder(1, 2).build().is_err());
    let t: TupleStyleWithSum = TupleStyleWithSumBuilder(1, 41).build().unwrap();
    dbg!(t);

    let t: RightTriangle = RightTriangleBuilder {
        side1: 3.0,
        side2: 4.0,
        hypotenuse: 5.0,
    }
    .build();
    dbg!(t);
}
