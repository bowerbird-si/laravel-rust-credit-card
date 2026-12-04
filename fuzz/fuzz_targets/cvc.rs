#![no_main]

use laravel_rust_credit_card_core::{Brand, DEFAULT_CVC_LENGTHS, is_valid_cvc_length};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    let accepted = is_valid_cvc_length(input, DEFAULT_CVC_LENGTHS);
    assert_eq!(
        accepted,
        Brand::Visa.is_valid_cvc(input) || Brand::AmericanExpress.is_valid_cvc(input)
    );
});
