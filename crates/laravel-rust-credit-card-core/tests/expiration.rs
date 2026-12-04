//! Tests for split and formatted expiration validation.

use laravel_rust_credit_card_core::{ExpirationError, ExpirationFormat, YearMonth};

#[test]
fn split_expiration_uses_one_clock_and_trims_ascii_whitespace() {
    let now = YearMonth::new(2099, 12).unwrap();
    assert_eq!(YearMonth::parse(" 99\x0b", "\t12", now), Ok(now));
    assert_eq!(YearMonth::parse("00", "12", now), Err(ExpirationError::Expired));
    assert_eq!(YearMonth::parse("2100", "1", now), Err(ExpirationError::Year));
    assert_eq!(YearMonth::parse("99\0", "12", now), Err(ExpirationError::Year));
    assert_eq!(YearMonth::parse("99", "12\x0c", now), Err(ExpirationError::Month));
}

#[test]
fn expiration_boundary_is_the_start_of_the_next_month() {
    assert!(YearMonth::parse("26", "2", YearMonth::new(2026, 2).unwrap()).is_ok());
    assert_eq!(
        YearMonth::parse("26", "2", YearMonth::new(2026, 3).unwrap()),
        Err(ExpirationError::Expired)
    );
}

#[test]
fn formatted_expiration_checks_calendar_and_php_year_pivot() {
    let now = YearMonth::new(2026, 1).unwrap();
    let date = ExpirationFormat::new("Y-m-d").unwrap();
    assert!(date.parse("2028-02-29", now).is_ok());
    assert_eq!(date.parse("2027-02-29", now), Err(ExpirationError::Format));
    let short = ExpirationFormat::new("n/y").unwrap();
    assert!(short.parse("2/69", now).is_ok());
    assert_eq!(short.parse("2/70", now), Err(ExpirationError::Year));
    assert_eq!(short.parse("02/69", now), Err(ExpirationError::Format));
}

#[test]
fn repeated_fields_must_round_trip_to_one_value() {
    let now = YearMonth::new(2026, 1).unwrap();
    let format = ExpirationFormat::new("Y-m H:i H:i").unwrap();
    assert!(format.parse("2026-03 12:35 12:35", now).is_ok());
    assert_eq!(
        format.parse("2026-03 12:35 13:35", now),
        Err(ExpirationError::Format)
    );
}
