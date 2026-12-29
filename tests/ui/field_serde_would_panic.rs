use static_builder::static_builder;

#[static_builder(panic_on_error, serde)]
pub struct Single {
    #[builder(validator = check)]
    a: i32,
}

fn check(_: &i32) -> Result<(), String> {
    Ok(())
}

fn main() {}
