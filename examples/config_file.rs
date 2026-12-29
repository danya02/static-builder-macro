//! Scenario: loading data you don't control, such as a config file or an API request.
//!
//! Use the `serde` flag so that parsing and validation are a single step,
//! and it's impossible to forget to validate what you have parsed.
//!
//! Run with `cargo run --example config_file`.

mod config {
    use static_builder::static_builder;

    #[static_builder(validator = validate, error_type = String, serde)]
    #[derive(Debug)]
    #[serde(deny_unknown_fields)]
    pub struct PoolConfig {
        url: String,
        #[serde(default)]
        min_connections: u32,
        max_connections: u32,
    }

    fn validate(it: &PoolConfigBuilder) -> Result<(), String> {
        if it.max_connections == 0 {
            return Err("max_connections must be at least 1".to_owned());
        }
        if it.min_connections > it.max_connections {
            return Err(format!(
                "min_connections ({}) is more than max_connections ({})",
                it.min_connections, it.max_connections
            ));
        }
        Ok(())
    }

    impl PoolConfig {
        pub fn describe(&self) -> String {
            let Self {
                url,
                min_connections,
                max_connections,
            } = self;
            format!("{url} with {min_connections} to {max_connections} connections")
        }
    }
}

use config::PoolConfig;

fn main() {
    // `min_connections` is missing, so its serde default is used
    let good = r#"{ "url": "db://localhost", "max_connections": 8 }"#;
    let config: PoolConfig = serde_json::from_str(good).unwrap();
    println!("loaded: {}", config.describe());

    // This is valid JSON with the right types, but it doesn't make sense
    let bad = r#"{ "url": "db://localhost", "min_connections": 9, "max_connections": 8 }"#;
    let error = serde_json::from_str::<PoolConfig>(bad).unwrap_err();
    println!("rejected: {error}");

    // Validation also applies to values nested in other types
    let list = format!("[{good}, {bad}]");
    assert!(serde_json::from_str::<Vec<PoolConfig>>(&list).is_err());
}
