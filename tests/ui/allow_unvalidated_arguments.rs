use static_builder::static_builder;

#[static_builder(serde, allow_unvalidated(Deserialize, Clone))]
pub struct Single {
    a: i32,
}

fn main() {}
