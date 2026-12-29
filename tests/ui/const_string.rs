use static_builder::static_builder;

#[static_builder(panic_on_error, const_fn)]
pub struct Name {
    name: String,
}

fn main() {}
