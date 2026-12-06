# Framework-free validation

Use laravel-rust-credit-card-core to validate card numbers, built-in and custom brands, security codes and expiration dates without any web framework dependency.

```toml
[dependencies]
laravel-rust-credit-card-core = "0.1"
```

## Parsing and brand detection

`Card::parse` strips ASCII whitespace (`' '`, `\t`, `\n`, `\r`, `\x0b`, `\x0c`), detects the first matching brand in `Brand::ALL`, verifies the allowed digit lengths and Luhn checksum, and discards the submitted number:

```rust
use laravel_rust_credit_card_core::{Brand, Card, CardType};

let card = Card::parse("4111 0000 0000 0008")?;
assert_eq!(card.brand(), Brand::Visa);
assert_eq!(card.brand().card_type(), CardType::Credit);
assert!(card.is_valid_cvc("012"));
assert!(!card.is_valid_cvc("0123"));
```

To require one specific brand instead of automatic detection, call `Brand::Visa.parse(input)`. For raw Luhn or CVC checks without brand lookup, call `passes_luhn(digits)` and `is_valid_cvc_length(cvc, lengths)`.

All validation errors are variants of `CreditCardError` (`Empty`, `UnknownBrand`, `Characters`, `Length`, `Checksum`, `Pattern`) and never include the submitted PAN.

## Built-in brands (`Brand::ALL`)

`Card::parse` checks these 15 built-in brands in order, matching `laravel-validation-rules/credit-card`:

| Variant | Name (`name()`) | Type | Lengths | CVC | Luhn |
| --- | --- | --- | --- | --- | --- |
| `Brand::Dankort` | `"dankort"` | Debit | 16 | 3 | Yes |
| `Brand::Forbrugsforeningen` | `"forbrugsforeningen"` | Debit | 16 | 3 | Yes |
| `Brand::Maestro` | `"maestro"` | Debit | 12–19 | 3 | Yes |
| `Brand::VisaElectron` | `"visaelectron"` | Debit | 16, 17 | 3 | Yes |
| `Brand::Elo` | `"elo"` | Credit | 16 | 3 | Yes |
| `Brand::AmericanExpress` | `"amex"` | Credit | 15, 16 | 4 | Yes |
| `Brand::DinersClub` | `"dinersclub"` | Credit | 14 | 3 | Yes |
| `Brand::Discover` | `"discover"` | Credit | 16 | 3 | Yes |
| `Brand::Jcb` | `"jcb"` | Credit | 16–19 | 3 | Yes |
| `Brand::Hipercard` | `"hipercard"` | Credit | 13, 16, 19 | 3 | Yes |
| `Brand::Mastercard` | `"mastercard"` | Credit | 16 | 3 | Yes |
| `Brand::UnionPay` | `"unionpay"` | Credit | 16–19 | 3 | No |
| `Brand::Visa` | `"visa"` | Credit | 13, 16 | 3 | Yes |
| `Brand::Mir` | `"mir"` | Credit | 16 | 3 | Yes |
| `Brand::Troy` | `"troy"` | Credit | 16 | 3 | Yes |

`Brand::UnionPay` checks prefix and length without running a Luhn checksum, matching the PHP package.

## Custom brand specifications (`CardSpec`)

Define private-label, gift or fleet cards with `CardSpec::builder`. The builder validates that prefixes, digit lengths and CVC lengths are nonempty and well-formed when constructed:

```rust
use laravel_rust_credit_card_core::{CardSpec, CardType};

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

## Expiration dates (`YearMonth` and `ExpirationFormat`)

Expiration checks take an explicit `YearMonth` clock so validation is deterministic in tests and services:

```rust
use laravel_rust_credit_card_core::{ExpirationFormat, YearMonth};

let today = YearMonth::new(2026, 12)?;

// Split year and month fields (two-digit years use `today`'s century):
let split = YearMonth::parse("26", "12", today)?;
assert_eq!(split, today);

// Precompiled formatted expiration string (two-digit years use PHP's 00-69 / 70-99 pivot):
let fmt = ExpirationFormat::new("m/y")?;
let parsed = fmt.parse("12/26", today)?;
assert_eq!(parsed, today);
```

- A card remains valid through the end of its expiration month (`expiration == today` succeeds; `expiration < today` returns `ExpirationError::Expired`).
- `ExpirationFormat::new` supports PHP date format tokens `Y`, `y`, `m`, `n`, `M`, `F`, `d`, `j`, `H`, `i`, `s`, and backslash-escaped literals.
- `ExpirationError` variants (`Year`, `Month`, `Expired`, `Format`) omit the submitted input text.
