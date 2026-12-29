//! Scenario: a domain type whose fields must agree with each other.
//!
//! Use this when no single field is invalid by itself, but some combinations are,
//! and callers need to react to the specific reason.
//! Once you have a `Booking`, you never need to check it again.
//!
//! Run with `cargo run --example domain_errors`.

mod booking {
    use static_builder::static_builder;
    use std::fmt;

    #[static_builder(validator = validate, error_type = BookingError)]
    #[derive(Debug, Clone)]
    pub struct Booking {
        first_day: u32,
        last_day: u32,
        guests: u32,
        beds: u32,
    }

    #[derive(Debug, PartialEq)]
    pub enum BookingError {
        EndsBeforeStart,
        NotEnoughBeds { missing: u32 },
    }

    impl fmt::Display for BookingError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::EndsBeforeStart => write!(f, "the booking ends before it starts"),
                Self::NotEnoughBeds { missing } => write!(f, "{missing} more beds needed"),
            }
        }
    }

    impl std::error::Error for BookingError {}

    fn validate(it: &BookingBuilder) -> Result<(), BookingError> {
        if it.last_day < it.first_day {
            return Err(BookingError::EndsBeforeStart);
        }
        if it.beds < it.guests {
            return Err(BookingError::NotEnoughBeds {
                missing: it.guests - it.beds,
            });
        }
        Ok(())
    }

    impl Booking {
        /// This subtraction can't overflow, because the validator checked the order.
        pub fn nights(&self) -> u32 {
            self.last_day - self.first_day
        }

        /// Neither can this one, because there are enough beds.
        pub fn spare_beds(&self) -> u32 {
            self.beds - self.guests
        }
    }
}

use booking::{Booking, BookingBuilder, BookingError};

/// The builder also converts with `try_into()`, so `?` works as usual.
fn book(first_day: u32, last_day: u32, guests: u32) -> Result<Booking, BookingError> {
    BookingBuilder {
        first_day,
        last_day,
        guests,
        beds: 2,
    }
    .try_into()
}

fn main() -> Result<(), BookingError> {
    let booking = book(10, 14, 2)?;
    println!(
        "booked {} nights, {} spare beds",
        booking.nights(),
        booking.spare_beds()
    );
    assert_eq!(booking.nights(), 4);

    for (first_day, last_day, guests) in [(14, 10, 2), (10, 14, 5)] {
        match book(first_day, last_day, guests) {
            Ok(_) => unreachable!("these bookings are invalid"),
            Err(BookingError::NotEnoughBeds { missing }) => println!("adding {missing} beds"),
            Err(error) => println!("rejected: {error}"),
        }
    }

    // This doesn't compile, because the fields of `Booking` are private here:
    // let invalid = Booking { first_day: 14, last_day: 10, guests: 2, beds: 2 };

    Ok(())
}
