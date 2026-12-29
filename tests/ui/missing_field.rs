use static_builder::static_builder;

#[static_builder]
pub struct Pair {
    a: i32,
    b: i32,
}

fn main() {
    let _ = PairBuilder { a: 1 }.build();
}
