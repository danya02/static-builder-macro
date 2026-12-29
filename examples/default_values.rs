//! Scenario: a validated struct with a `Default` that isn't validated every time.
//!
//! Deriving `Default` on a struct with a validator is a compile error,
//! because the derived value might be invalid. There are two ways around it.
//!
//! Run with `cargo run --example default_values`.

mod limits {
    use static_builder::static_builder;

    /// The best option: the default is a constant, which is validated at compile time
    /// and costs nothing at runtime. All zeros would be invalid here.
    #[static_builder(validator = validate_volume, panic_on_error, const_fn)]
    #[derive(Debug, PartialEq)]
    pub struct Volume {
        level: u8,
        max: u8,
    }

    const fn validate_volume(it: &VolumeBuilder) -> Result<(), &'static str> {
        if it.max == 0 {
            return Err("max must not be zero");
        }
        if it.level > it.max {
            return Err("level must not be more than max");
        }
        Ok(())
    }

    impl Default for Volume {
        fn default() -> Self {
            const DEFAULT: Volume = VolumeBuilder { level: 5, max: 10 }.build();
            DEFAULT
        }
    }

    /// The alternative, for example when a field is a `String` or a `Vec`:
    /// promise that the derived default is valid. Nothing checks this for you,
    /// so it's a good idea to test it, like `main` does below.
    #[static_builder(validator = validate_tags, error_type = String, allow_unvalidated(Default))]
    #[derive(Debug, Default, PartialEq)]
    pub struct Tags {
        names: Vec<String>,
        // The derive also applies to the builder, so `..Default::default()` works there
        separator: Option<char>,
    }

    fn validate_tags(it: &TagsBuilder) -> Result<(), String> {
        match it.names.iter().find(|name| name.is_empty()) {
            Some(_) => Err("tags must not be empty".to_owned()),
            None => Ok(()),
        }
    }
}

use limits::{Tags, TagsBuilder, Volume};

fn main() {
    println!("{:?}", Volume::default());
    println!("{:?}", Tags::default());

    // The default builder is validated, so this confirms that the default is valid
    assert_eq!(TagsBuilder::default().build(), Ok(Tags::default()));

    let tags = TagsBuilder {
        names: vec!["rust".to_owned()],
        ..Default::default()
    };
    println!("{:?}", tags.build().unwrap());
}
