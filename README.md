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

Deriving `Deserialize` without the flag, or deriving `Default`, would bypass the validator, so both are compile errors.
If you know that the derived implementation only produces valid values, opt out with `allow_unvalidated(Default)`.
Derives placed above `#[static_builder]` can't be detected, so put them below it.

With the `const_fn` and `panic_on_error` flags, an invalid constant is a compile error.
Validators must be `const fn`s, and the fields can't have destructors, which excludes types like `String`.

Fields can also have their own validators, which run before the one for the struct:

```rust
#[builder(validator = validate_port, map_err = ConfigError::HttpPort)]
http_port: u16,
```

## When to use this

| Scenario | Example |
|---|---|
| Trying out the basics | [`basic`](examples/basic.rs) |
| Fields must agree with each other, and callers handle specific errors | [`domain_errors`](examples/domain_errors.rs) |
| Rules about single fields, possibly shared between fields | [`field_validators`](examples/field_validators.rs) |
| Loading config files or requests you don't control | [`config_file`](examples/config_file.rs) |
| Checking hand-written constants during the build | [`const_table`](examples/const_table.rs) |
| Some fields are optional, or values are modified later | [`optional_fields`](examples/optional_fields.rs) |
| Implementing `Default` without validating it every time | [`default_values`](examples/default_values.rs) |

Run one with `cargo run --example <name>`.

You probably don't need this if:

- Any combination of field values is valid. Use a plain struct with public fields.
- You are only restricting a single value. Consider [`nutype`](https://docs.rs/nutype).
- You want chained setters. Consider [`bon`](https://bon-rs.com).

Private fields only protect the struct from code outside its module, so define it in its own module, like the examples do.
