#![no_main]

use laravel_rust_credit_card_core::{ExpirationFormat, YearMonth};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    let now = YearMonth::new(2026, 2).unwrap();
    if let Some((format, value)) = input.split_once('\n') {
        if let Ok(format) = ExpirationFormat::new(format) {
            let _ = format.parse(value, now);
        }
    }
    if let Some((year, month)) = input.split_once('/') {
        let _ = YearMonth::parse(year, month, now);
    }
});
