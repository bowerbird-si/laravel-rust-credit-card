//! Rust port of laravel-validation-rules/credit-card: credit card number, expiration date, and CVC validation rules.
//!
//! Upstream: <https://github.com/laravel-validation-rules/credit-card>
//!
//! ```
//! assert_eq!(laravel_rust_credit_card::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_credit_card::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}

mod rules;

pub use laravel_rust_credit_card_core::{
    Brand, Card, CardSpec, CardSpecBuilder, CardSpecError, CardType, CreditCardError, DEFAULT_CVC_LENGTHS,
    ExpirationError, ExpirationFormat, YearMonth, is_valid_cvc_length, passes_luhn,
};
pub use rules::{CardCvc, CardExpirationDate, CardExpirationMonth, CardExpirationYear, CardNumber};

/// PHP translation keys for applications configuring their own translations.
pub mod messages;
