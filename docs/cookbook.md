# Cookbook

Tested Rust recipes for grouped card numbers, brand-restricted parsing, private-label `CardSpec` rules, expiration dates and browser checkouts.

Runnable versions of these recipes are compiled and verified in `crates/laravel-rust-credit-card/tests/cookbook.rs`.

## Parse a grouped PAN and check its CVC

`Card::parse` strips ASCII spaces, tabs, newlines, vertical tabs and form feeds before recognizing one of the 15 built-in brands, verifies length and Luhn checksum, and returns an immutable `Card` holding only brand metadata (never the PAN):

```rust
use laravel_rust_credit_card::{Brand, Card, CardType};

let card = Card::parse("4111 0000 0000 0008")?;
assert_eq!(card.brand(), Brand::Visa);
assert_eq!(card.brand().card_type(), CardType::Credit);
assert!(card.is_valid_cvc("012"));
assert!(!card.is_valid_cvc("0123")); // Visa expects 3 digits; Amex expects 4
```

Keep card numbers and CVC codes in `String` fields rather than integers so leading zeros (such as `"012"`) are preserved.

## Require a specific brand

When a checkout or loyalty screen accepts only one brand, call `Brand::parse` directly instead of `Card::parse`:

```rust
use laravel_rust_credit_card::{Brand, CreditCardError};

let visa = Brand::Visa.parse("4111 0000 0000 0008")?;
assert_eq!(visa.brand(), Brand::Visa);

// Brand::parse checks length and Luhn before prefix, so a 15-digit Amex number
// returns CreditCardError::Length (a 16-digit non-Visa number returns Pattern):
let wrong = Brand::Visa.parse("3782 8224 6310 005");
assert!(matches!(
    wrong,
    Err(CreditCardError::Length | CreditCardError::Pattern)
));
```

## Define a private-label `CardSpec`

Build custom store or fleet card rules with `CardSpec::builder`. Display name defaults to the spec name and Luhn defaults to `true`; prefixes, lengths and CVC lengths must all be non-empty:

```rust
use laravel_rust_credit_card::{CardSpec, CardType};

let fleet = CardSpec::builder("acme_fleet", CardType::Credit)
    .display_name("Acme Fleet")
    .prefixes(["9012"])
    .lengths([16])
    .cvc_lengths([3])
    .luhn(false)
    .build()?;

fleet.validate("9012 0000 0000 1234")?;
assert!(fleet.is_valid_cvc("999"));
```

A custom `CardSpec` validates directly through `spec.validate(...)` and `spec.is_valid_cvc(...)`; it does not register into `Card::parse`'s automatic built-in brand table.

## Check split and formatted expiration dates with a fixed clock

Pass an explicit `YearMonth` reference clock in core logic and tests so month-boundary and two-digit year pivot behavior stay deterministic:

```rust
use laravel_rust_credit_card::{ExpirationFormat, YearMonth};

let now = YearMonth::new(2026, 12)?;

// Expiration month itself is still valid:
assert_eq!(YearMonth::parse("2026", "12", now)?, YearMonth::new(2026, 12)?);
assert!(YearMonth::parse("2026", "11", now).is_err());

// Formatted dates support PHP tokens (m/y uses PHP's 00–69 -> 2000–2069 pivot):
let fmt = ExpirationFormat::new("m/y")?;
assert_eq!(fmt.parse("12/26", now)?, YearMonth::new(2026, 12)?);
assert!(fmt.parse("01/70", now).is_err()); // 1970 fails the current-century check (ExpirationError::Year)
```

## Laravel browser checkout with `dont_flash` and custom messages

Validate a checkout form with `CardNumber`, `CardCvc::for_field` and `CardExpirationDate`, customize rule-specific messages **before** `.message(...)`, and register sensitive fields in `errors.dont_flash(...)` so failed redirects never flash card data into the session:

```rust
use laravel::{Application, http::Request};
use laravel_rust_credit_card::{CardCvc, CardExpirationDate, CardNumber};

#[laravel::input]
#[validate(anyone)]
struct CheckoutForm {
    #[validate(
        required,
        CardNumber::new()
            .checksum_message("Check the card number digits.")
            .length_message("Card number length is invalid.")
    )]
    card_number: String,

    #[validate(required, CardCvc::for_field("card_number"))]
    cvc: String,

    #[validate(
        required,
        CardExpirationDate::new("m/y")
            .format_message("Use MM/YY.")
            .expired_message("This card has expired.")
    )]
    expiration: String,

    cardholder: String,
}

async fn submit(request: Request) -> laravel::Result<()> {
    request.validate::<CheckoutForm>().await?;
    Ok(())
}

let app = Application::configure()
    .with_errors(|errors, _| {
        errors.dont_flash(["card_number", "cvc"]);
    })
    .with_routing(|routes, _| {
        routes.web(|route| {
            route.post("/checkout", submit);
        });
    })
    .create();
```

In Laravel for Rust 0.3, `dont_flash` matches literal paths—if you collect an array of cards under `cards`, exclude `"cards"` as a whole rather than `"cards.*.cvc"`. Never pass card numbers or CVCs in URL query strings.

## Next steps

- Review all rule options and message constants in [Validation rules](rules.md).
- Look up error variants and brand lengths in [Troubleshooting](troubleshooting.md).
