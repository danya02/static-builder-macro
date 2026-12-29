//! Scenario: constants and lookup tables written by hand in the source code.
//!
//! Use `const_fn` with `panic_on_error` so that a typo in a constant fails the build,
//! rather than a test or a user's machine.
//!
//! Run with `cargo run --example const_table`.

mod pwm {
    use static_builder::static_builder;

    /// Settings for a hypothetical PWM peripheral.
    #[static_builder(validator = validate, panic_on_error, const_fn)]
    #[derive(Debug)]
    pub struct PwmConfig {
        period_ticks: u16,
        duty_ticks: u16,
    }

    const fn validate(it: &PwmConfigBuilder) -> Result<(), &'static str> {
        if it.period_ticks == 0 {
            return Err("period must not be zero");
        }
        if it.duty_ticks > it.period_ticks {
            return Err("duty must not be longer than the period");
        }
        Ok(())
    }

    impl PwmConfig {
        /// This can't divide by zero, because the validator checked the period.
        pub const fn duty_percent(&self) -> u32 {
            self.duty_ticks as u32 * 100 / self.period_ticks as u32
        }
    }
}

use pwm::{PwmConfig, PwmConfigBuilder};

const BRIGHTNESS: [PwmConfig; 3] = [
    PwmConfigBuilder {
        period_ticks: 1000,
        duty_ticks: 0,
    }
    .build(),
    PwmConfigBuilder {
        period_ticks: 1000,
        duty_ticks: 250,
    }
    .build(),
    // Try changing this to 1001. The build fails with:
    // error[E0080]: evaluation panicked: duty must not be longer than the period
    PwmConfigBuilder {
        period_ticks: 1000,
        duty_ticks: 1000,
    }
    .build(),
];

fn main() {
    for level in &BRIGHTNESS {
        println!("{level:?} is {}%", level.duty_percent());
    }
    assert_eq!(BRIGHTNESS[1].duty_percent(), 25);
}
