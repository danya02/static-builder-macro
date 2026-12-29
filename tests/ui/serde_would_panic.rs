use static_builder::static_builder;

#[static_builder(validator = validate, panic_on_error, serde)]
pub struct Pair {
    a: i32,
    b: i32,
}

fn validate(_: &PairBuilder) -> Result<(), String> {
    Ok(())
}

fn main() {}
