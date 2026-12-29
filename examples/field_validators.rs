//! Scenario: rules about single fields, some of them shared between fields.
//!
//! Use `#[builder(validator = ...)]` to reuse small validators,
//! and keep the validator of the struct for rules that involve several fields.
//!
//! If a rule applies to a value everywhere in your program, prefer a separate type
//! for it (such as `struct Port(u16)`), so that it only needs to be checked once.
//!
//! Run with `cargo run --example field_validators`.

mod server {
    use static_builder::static_builder;

    #[static_builder(validator = validate, error_type = ServerError)]
    #[derive(Debug)]
    pub struct Server {
        #[builder(validator = not_blank, map_err = ServerError::Name)]
        name: String,
        // Both ports have the same rule, but `map_err` tells which one was wrong
        #[builder(validator = unprivileged, map_err = ServerError::HttpPort)]
        http_port: u16,
        #[builder(validator = unprivileged, map_err = ServerError::AdminPort)]
        admin_port: u16,
    }

    impl Server {
        pub fn describe(&self) -> String {
            let Self {
                name,
                http_port,
                admin_port,
            } = self;
            format!("{name} on port {http_port}, admin on port {admin_port}")
        }
    }

    #[derive(Debug, PartialEq)]
    pub enum ServerError {
        Name(&'static str),
        HttpPort(&'static str),
        AdminPort(&'static str),
        SamePort,
    }

    fn not_blank(text: &str) -> Result<(), &'static str> {
        if text.trim().is_empty() {
            return Err("must not be blank");
        }
        Ok(())
    }

    fn unprivileged(port: &u16) -> Result<(), &'static str> {
        if *port < 1024 {
            return Err("must be at least 1024");
        }
        Ok(())
    }

    /// This only runs once all fields are valid by themselves.
    fn validate(it: &ServerBuilder) -> Result<(), ServerError> {
        if it.http_port == it.admin_port {
            return Err(ServerError::SamePort);
        }
        Ok(())
    }
}

use server::{Server, ServerBuilder, ServerError};

fn server(name: &str, http_port: u16, admin_port: u16) -> Result<Server, ServerError> {
    ServerBuilder {
        name: name.to_owned(),
        http_port,
        admin_port,
    }
    .build()
}

fn main() {
    println!("{}", server("web", 8080, 9090).unwrap().describe());

    for (name, http_port, admin_port, expected) in [
        (" ", 8080, 9090, ServerError::Name("must not be blank")),
        (
            "web",
            80,
            9090,
            ServerError::HttpPort("must be at least 1024"),
        ),
        (
            "web",
            8080,
            90,
            ServerError::AdminPort("must be at least 1024"),
        ),
        ("web", 8080, 8080, ServerError::SamePort),
    ] {
        let error = server(name, http_port, admin_port).unwrap_err();
        println!("rejected: {error:?}");
        assert_eq!(error, expected);
    }
}
