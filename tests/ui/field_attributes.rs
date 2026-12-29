use static_builder::static_builder;

#[static_builder]
pub struct Pair {
    #[builder(map_err = Some)]
    a: i32,
    #[builder(validater = check)]
    b: i32,
}

fn main() {}
