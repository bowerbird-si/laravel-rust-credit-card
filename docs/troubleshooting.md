# Troubleshooting

Look up error variants, built-in brand lengths and CVC rules, and fixes for common card validation, expiration and browser-form issues.

## Error reference

| Type & variant | Meaning | Fix |
| --- | --- | --- |
| `CreditCardError::Empty` | Explicit brand or spec received empty input after ASCII whitespace stripping | Require non-empty input before parsing |
| `CreditCardError::UnknownBrand` | `Card::parse` did not match any of the 15 built-in brand prefixes (including blank input) | Check input digits or use a custom `CardSpec` |
| `CreditCardError::Characters` | Input contains a character other than an ASCII digit or stripped whitespace (such as hyphens `-`, NBSP or letters) | Strip hyphens or non-ASCII separators in your UI/normalizer if you want to allow them |
| `CreditCardError::Length` | Digit count does not match the matched brand's allowed lengths | Check brand length rules below |
| `CreditCardError::Checksum` | Luhn check failed (all built-ins except `Brand::UnionPay` require Luhn) | Re-enter card digits |
| `CreditCardError::Pattern` | Explicit `Brand::parse` or `CardSpec::validate` prefix did not match (checked only after length and Luhn pass) | Verify the card belongs to the expected brand |
| `CardSpecError::{Name, Prefix, Lengths, CvcLengths}` | Invalid custom `CardSpec` configuration (empty name, empty prefix list or empty/non-digit prefix, empty or zero lengths) | Provide a non-empty name, non-empty ASCII-digit prefixes and positive length lists |
| `ExpirationError::{Year, Month, Expired, Format}` | Out-of-range or out-of-century year (`Year`), invalid month (`Month`), past month (`Expired`), or invalid format / text mismatch / invalid calendar date (`Format`) | Use supported tokens (`Y y m n M F d j H i s`) and check century/expiration rules |

Errors never repeat the submitted card number or CVC.

## Built-in brand recognition order and rules

`Card::parse` checks brands in this fixed order (first matched prefix wins even if its length or checksum fails):

| Order | Brand | Type | Allowed lengths | CVC length | Luhn |
| --- | --- | --- | --- | --- | --- |
| 1 | `Dankort` | debit | 16 | 3 | yes |
| 2 | `Forbrugsforeningen` | debit | 16 | 3 | yes |
| 3 | `Maestro` | debit | 12–19 | 3 | yes |
| 4 | `VisaElectron` | debit | 16, 17 | 3 | yes |
| 5 | `Elo` | credit | 16 | 3 | yes |
| 6 | `AmericanExpress` | credit | 15, 16 | 4 | yes |
| 7 | `DinersClub` | credit | 14 | 3 | yes |
| 8 | `Discover` | credit | 16 | 3 | yes |
| 9 | `Jcb` | credit | 16–19 | 3 | yes |
| 10 | `Hipercard` | credit | 13, 16, 19 | 3 | yes |
| 11 | `Mastercard` | credit | 16 | 3 | yes |
| 12 | `UnionPay` | credit | 16–19 | 3 | no |
| 13 | `Visa` | credit | 13, 16 | 3 | yes |
| 14 | `Mir` | credit | 16 | 3 | yes |
| 15 | `Troy` | credit | 16 | 3 | yes |

## Common symptoms and fixes

### Card number with hyphens (`4111-0000-0000-0008`) fails validation

- **Cause:** Normalization strips ASCII spaces, tabs, LF, CR, VT and FF—not hyphens (`-`) or non-breaking spaces (NBSP).
- **Fix:** Remove hyphens in your frontend mask or normalize them before calling `Card::parse` if your UX formats cards with dashes.

### `passes_luhn("4111 0000 0000 0008")` returns `false`

- **Cause:** `passes_luhn` and `is_valid_cvc_length` require strict non-empty ASCII digit strings and do **not** strip spaces.
- **Fix:** Use `Card::parse` for formatted input, or strip whitespace before calling `passes_luhn`.

### Calling `.checksum_message(...)` after `.message(...)` fails to compile

- **Cause:** `.message(...)` consumes the rule and returns a framework `laravel::validation::Rule`, whereas `.checksum_message(...)`, `.length_message(...)`, `.invalid_message(...)`, `.format_message(...)` and `.expired_message(...)` live on the concrete rule type.
- **Fix:** Chain rule-specific message overrides **before** calling `.message(...)` (or omit `.message(...)` when using per-failure overrides).

### `CardExpirationDate::new("m/U")` rejects every input

- **Cause:** Supported format tokens are `Y y m n M F d j H i s`, backslash escapes and literal separators (such as `/`, `-` and spaces), with at least one token required; unknown letters, digits and `! | + # ? ;` are invalid. An invalid format does not fail `CardExpirationDate::new(...)`; instead every submitted value fails with the format error.
- **Fix:** Use only supported expiration tokens, or validate the format once at startup with `ExpirationFormat::new(...)`.

### Two-digit year `"70"` fails even in 2026

- **Cause:** In `ExpirationFormat` / `CardExpirationDate`, `y` applies PHP's pivot (`00–69` -> `2000–2069`, `70–99` -> `1970–1999`) before checking the current century, so `"70"` parses as `1970` and fails the current-century check (`ExpirationError::Year` in the core API; `CardExpirationDate` routes all non-`Format` errors to `expired_message`).
- **Fix:** Use four-digit `Y` for dates beyond 2069, or split year/month fields (`CardExpirationYear` / `CardExpirationMonth`).

### Failed checkout redirects flash card numbers into the session

- **Cause:** Laravel flashes request input on validation redirect unless fields are explicitly excluded.
- **Fix:** Add `errors.dont_flash(["card_number", "cvc"])` in `Application::configure().with_errors(...)`. In Laravel for Rust 0.3, `dont_flash` matches literal paths, so exclude a whole nested array key (such as `"cards"`) rather than `"cards.*.cvc"`.

## Next steps

- Review all validation rules in [Validation rules](rules.md).
- Compare PHP differences in [Migrating from PHP](migrating-from-php.md).
