use static_builder::static_builder;

// The macro can't see this derive, which would bypass validation.
// It must be a compile error, not a silent bypass.
#[derive(serde::Deserialize)]
#[static_builder(serde)]
pub struct Pair {
    a: i32,
    b: i32,
}

fn main() {}
