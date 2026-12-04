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
