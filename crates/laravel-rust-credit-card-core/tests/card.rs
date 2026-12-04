//! Tests for PAN detection, validation order, and redaction.

use laravel_rust_credit_card_core::{Brand, Card, CreditCardError, DEFAULT_CVC_LENGTHS, is_valid_cvc_length};

#[test]
fn detects_brand_after_normalization_without_fallback() {
    assert_eq!(
        Card::parse(" 40\x0b26000000000010").ok().map(|card| card.brand()),
        Some(Brand::VisaElectron)
    );
    assert!(matches!(
        Card::parse("4026000000002"),
        Err(CreditCardError::Length)
    ));
}

#[test]
fn direct_validation_checks_characters_before_length() {
    assert!(matches!(
        Brand::Visa.parse("4x"),
        Err(CreditCardError::Characters)
    ));
    assert!(matches!(Brand::Visa.parse("0"), Err(CreditCardError::Length)));
}

#[test]
fn cvc_only_accepts_ascii_digits_of_an_allowed_length() {
    assert!(is_valid_cvc_length("012", DEFAULT_CVC_LENGTHS));
    assert!(Brand::AmericanExpress.is_valid_cvc("0123"));
    assert!(!Brand::AmericanExpress.is_valid_cvc("012"));
    assert!(!is_valid_cvc_length("123\n", DEFAULT_CVC_LENGTHS));
}

#[test]
fn card_and_error_diagnostics_omit_input() {
    let candidate = "6200000000000000";
    let card = Card::parse(candidate).unwrap();
    assert!(!format!("{card:?}").contains(candidate));
    let err = Brand::Visa.parse(candidate).unwrap_err();
    assert!(!format!("{err:?} {err}").contains(candidate));
}

#[test]
fn custom_card_uses_typed_metadata_and_validates_number_and_security_code() {
    use laravel_rust_credit_card_core::{CardSpec, CardType};

    let spec = CardSpec::builder("example", CardType::Debit)
        .prefixes(["98765432"])
        .lengths([12])
        .cvc_lengths([4])
        .luhn(false)
        .build()
        .unwrap();
    assert_eq!(spec.card_type(), CardType::Debit);
    assert_eq!(spec.validate("9876 5432 0000"), Ok(()));
    assert_eq!(spec.validate("9876 5433 0000"), Err(CreditCardError::Pattern));
    assert!(spec.is_valid_cvc("0012"));
    assert!(!spec.is_valid_cvc("012"));
}

#[test]
fn standalone_luhn_checks_only_nonempty_ascii_digits() {
    use laravel_rust_credit_card_core::passes_luhn;

    assert!(passes_luhn("4111000000000008"));
    assert!(passes_luhn("370000000000002"));
    for invalid in ["", "4111000000000009", "4111 0000 0000 0008", "０"] {
        assert!(!passes_luhn(invalid));
    }
}

#[test]
fn custom_lengths_are_positive_and_have_no_package_limit() {
    use laravel_rust_credit_card_core::{CardSpec, CardSpecError, CardType};

    let builder = CardSpec::builder("example", CardType::Credit)
        .prefixes(["8"])
        .luhn(false);
    assert!(matches!(
        builder.clone().lengths([0]).cvc_lengths([3]).build(),
        Err(CardSpecError::Lengths)
    ));
    assert!(matches!(
        builder.clone().lengths([16]).cvc_lengths([0]).build(),
        Err(CardSpecError::CvcLengths)
    ));
    let spec = builder.lengths([4096]).cvc_lengths([4096]).build().unwrap();
    let digits = "8".repeat(4096);
    assert_eq!(spec.validate(&digits), Ok(()));
    assert!(spec.is_valid_cvc(&digits));
    assert!(is_valid_cvc_length(&digits, &[4096]));
}
