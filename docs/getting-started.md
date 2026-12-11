# Getting started

Install laravel-rust-credit-card to validate card numbers, security codes and expiration dates in Laravel for Rust requests or standalone Rust code.

## Choose a crate

| Crate | Purpose | Framework dependency |
| --- | --- | --- |
| `laravel-rust-credit-card` | Five Laravel validation rules (`CardNumber`, `CardCvc`, `CardExpirationDate`, `CardExpirationYear`, `CardExpirationMonth`), translation keys, plus re-exports of the core types. | `laravel-rust` 0.3 |
| `laravel-rust-credit-card-core` | Standalone `Card`, `Brand`, `CardSpec`, `YearMonth`, `ExpirationFormat`, `passes_luhn`, and `is_valid_cvc_length`. | None |

## Install in a Laravel for Rust app

Add both `laravel-rust` and `laravel-rust-credit-card` to `Cargo.toml`:

```toml
[dependencies]
laravel-rust = { version = "0.3", default-features = false }
laravel-rust-credit-card = "0.2"
```

## Validate a checkout request

Attach the rules directly to a `#[laravel::input]` struct. Sibling rules such as `CardCvc::for_field("card_number")` inspect the submitted card number automatically:

```rust
use laravel_rust_credit_card::{CardCvc, CardExpirationDate, CardNumber};

#[laravel::input]
#[validate(anyone)]
struct Checkout {
    #[validate(required, CardNumber::new())]
    card_number: String,

    #[validate(required, CardCvc::for_field("card_number"))]
    cvc: String,

    #[validate(required, CardExpirationDate::new("m/y"))]
    expiration: String,
}
```

## Exclude card fields from session flashing

When browser form validation fails and redirects back, Laravel flashes submitted inputs to the session unless excluded. Always exclude PAN and CVC fields with `Errors::dont_flash`:

```rust
laravel::Application::configure().with_errors(|errors, _| {
    errors.dont_flash(["card_number", "cvc"]);
});
```

Both crates discard the submitted card number after validation and omit PAN/CVC values from all error messages and `Debug` output.

## Standalone validation without Laravel

If you only need card brand detection, Luhn checks, CVC length validation and expiration parsing outside a Laravel app, depend on the core crate directly:

```toml
[dependencies]
laravel-rust-credit-card-core = "0.2"
```

```rust
use laravel_rust_credit_card_core::{Brand, Card, YearMonth};

let card = Card::parse("4111 0000 0000 0008")?;
assert_eq!(card.brand(), Brand::Visa);
assert!(card.is_valid_cvc("012"));

let today = YearMonth::new(2026, 12)?;
let expiration = YearMonth::parse("26", "12", today)?;
assert_eq!(expiration, today);
```

## Next steps

- [Validation rules](rules.md) — all five Laravel rules, custom messages, translation keys and browser form security.
- [Framework-free validation](core.md) — built-in brands, custom `CardSpec` definitions and `ExpirationFormat` tokens.
- [Cookbook](cookbook.md) — compiled recipes for checkout forms, custom fleet cards and `dont_flash` tests.
- [Troubleshooting](troubleshooting.md) — common failure causes, whitespace normalization and two-digit year pivots.
