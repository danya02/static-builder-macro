use static_builder::static_builder;

#[static_builder(validator = check)]
#[derive(Debug, Default, serde::Deserialize)]
pub struct Both {
    a: i32,
}

// Validators on fields count too, and allowing one derive doesn't allow the other
#[static_builder(allow_unvalidated(Deserialize))]
#[derive(Default, serde::Deserialize)]
pub struct OnField {
    #[builder(validator = check)]
    a: i32,
}

fn check<T>(_: &T) -> Result<(), String> {
    Ok(())
}

fn main() {}
