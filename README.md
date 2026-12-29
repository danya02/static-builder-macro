# static-builder-macro
Rust macro to implement the "static builder" pattern

The macro generates a twin of your struct with public fields, which is validated when converted to the real one.
Since it is created with a struct literal, forgetting a field is a compile error.

```rust
use static_builder::static_builder;

#[static_builder(validator = validate_range, error_type = String, serde)]
#[derive(Debug)]
pub struct Range {
    lo: i32,
    hi: i32,
}

fn validate_range(it: &RangeBuilder) -> Result<(), String> {
    if it.lo <= it.hi { Ok(()) } else { Err("lo > hi".to_owned()) }
}

let range = RangeBuilder { lo: 1, hi: 2 }.build()?;
```

With the `serde` flag, `Range` also implements `Deserialize`, and invalid input is rejected with the validator's error.
This requires `serde` with the `derive` feature in your crate.
Without the flag, deriving `Deserialize` yourself **bypasses the validator**.
