# Specification: Credit card validation

This document specifies the behaviour of `laravel-rust-credit-card` (and its framework-free core `laravel-rust-credit-card-core`), an independent MIT-licensed implementation of the public behaviour of `laravel-validation-rules/credit-card` `1.12.3` (`194f41f4fc7d8078e3c1dba84faa30bc9c9add13`, Apache-2.0).

Implementers must work only from this specification, the public standards listed below, the upstream package's published README, and the generated conformance fixtures under `conformance/fixtures/`. Implementers must never read the upstream PHP source code or upstream PHP test suite.

## 1. Public specifications and references

1. **ISO/IEC 7812-1** — Identification cards: Identification of issuers (Issuer Identification Number / IIN prefix structure, Primary Account Number / PAN structure, and Annex B Luhn mod-10 check digit algorithm).
2. **Published card-network issuer specifications** — Public IIN ranges, card lengths, and security-code lengths published by Visa, Visa Electron, Mastercard, American Express, Discover, Diners Club International, JCB, Maestro, UnionPay, Dankort, Forbrugsforeningen, Elo, Hipercard, Mir, and Troy.
3. **ISO 8601 / Gregorian calendar rules** — Year/month ordering, month lengths (28/29/30/31 days), and Gregorian leap-year rules (divisible by 4, except centuries not divisible by 400).
4. **PHP `DateTimeImmutable::createFromFormat` specification** — Format string parsing, the leading `!` reset flag (which resets unspecified date/time components to Unix epoch defaults `1970-01-01 00:00:00` instead of copying the current day of month), two-digit year pivot (`00`–`69` -> `2000`–`2069`, `70`–`99` -> `1970`–`1999`), month names (`M` English three-letter abbreviations, `F` English full names), numeric months (`m`, `n`), days (`d`, `j`), and backslash literal escapes.
5. **Laravel validation rule behaviour** — Non-implicit rules skip absent and blank attributes. Custom rules report structured validation messages with `:attribute` substitution. See §6.1 for framework-specific null handling.

## 2. Architecture and crate split

The Rust package is a lockstep workspace of two crates:

- **`laravel-rust-credit-card-core`** — Framework-free pure Rust library with zero runtime dependencies. Provides card brand definitions, automatic brand recognition, direct per-brand validation, Luhn mod-10 verification, custom card specification validation, CVC validation, and clock-injected expiration year/month/date validation.
- **`laravel-rust-credit-card`** — Thin adapter for `laravel-rust` `0.2` (`default-features = false`). Re-exports core types and implements five stateless `laravel::validation::ValidationRule` types corresponding to PHP's `CardNumber`, `CardCvc`, `CardExpirationYear`, `CardExpirationMonth`, and `CardExpirationDate`, together with `From<RuleType> for Rule`, sibling-field lookup via `Field::get`, and per-category message customization.

Both crates enforce `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`, `clippy::unwrap_used = "deny"`, `clippy::expect_used = "deny"`, and `#[non_exhaustive]` on public enums and error types.

## 3. Card brands and recognition contract

### 3.1 Built-in card brands and recognition priority

Automatic card detection (corresponding to `Factory::makeFromNumber`) evaluates the 15 built-in brands in a fixed priority order so narrower debit and regional IIN ranges take precedence over broader prefixes (for example, Visa Electron and Elo before Visa, Dankort and Maestro before Mastercard, Elo before Discover and UnionPay, Diners Club before Hipercard, and Discover before UnionPay).

Automatic detection commits to the **first** brand whose prefix rule matches. If the number fails subsequent digit, length, or checksum validation under that matched brand, detection returns that failure and does **not** fall through to later brands.

Each rule below matches from the start of the normalized input. The prefix must be present in full. Only American Express, Diners Club, JCB's `35` branch, and Hipercard require additional digits after the stated prefix. The described digits must be ASCII. The rest of the input is checked separately, so a recognized prefix can be followed by invalid characters or by too few or too many digits. For UnionPay and Troy the six-digit exclusions apply once all six digits are present.

For example, `34`, `300`, and `3500` match no brand. `340`, `3000`, and `35000` match American Express, Diners Club, and JCB respectively, then fail on length. `4`, `9`, `62`, and `65` already match Visa, Troy, UnionPay, and Discover and also fail on length. When a short prefix could match a broader rule, the broader brand can still win until all digits of the narrower prefix are present. The `recognition` fixtures exercise these boundaries.

The following brands are listed in recognition order. Their metadata, PAN and CVC lengths, and checksum settings also apply when validating a brand directly.

1. **Dankort** (`Cards\Dankort`)
   - Metadata: type `"debit"`, name `"dankort"`, brand `"Dankort"`.
   - Prefix: starts with `5019`.
   - Allowed PAN lengths: 16.
   - Allowed CVC lengths: 3.
   - Luhn check: required.

2. **Forbrugsforeningen** (`Cards\Forbrugsforeningen`)
   - Metadata: type `"debit"`, name `"forbrugsforeningen"`, brand `"Forbrugsforeningen"`.
   - Prefix: starts with `600`.
   - Allowed PAN lengths: 16.
   - Allowed CVC lengths: 3.
   - Luhn check: required.

3. **Maestro** (`Cards\Maestro`)
   - Metadata: type `"debit"`, name `"maestro"`, brand `"Maestro"`.
   - Prefix: starts with `5018`, `502`, `503`, `505`, `56`, `57`, `58`, `61`, `639`, `67`, `68`, or `69`. Numbers beginning with `506`, `507`, or `508` reach Mastercard unless the six-digit prefix is in Elo's `506699`–`506778` range.
   - Allowed PAN lengths: 12, 13, 14, 15, 16, 17, 18, 19.
   - Allowed CVC lengths: 3.
   - Luhn check: required.

4. **Visa Electron** (`Cards\VisaElectron`)
   - Metadata: type `"debit"`, name `"visaelectron"`, brand `"Visa Electron"`.
   - Prefix: starts with `4026`, `417500`, `4405`, `4508`, `4844`, `4913`, or `4917`.
   - Allowed PAN lengths: 16, 17.
   - Allowed CVC lengths: 3.
   - Luhn check: required.
   - Precedence note: a 13-digit number starting with a Visa Electron prefix (such as `4026...`) matches Visa Electron first and fails with a length error rather than falling through to Visa.

5. **Elo** (`Cards\Elo`)
   - Metadata: type `"credit"`, name `"elo"`, brand `"Elo"`.
   - Any of the following observed six-digit prefixes recognizes Elo. Ranges include both endpoints.
     - `401178`–`401179`, `431274`, `438935`, `451416`, `457393`, `457631`–`457632`
     - `504175`, `506699`–`506778`, `509000`–`509999`
     - `627780`, `636297`, `636368`
     - `650031`–`650033`, `650035`–`650051`
     - `650405`–`650439`, `650480`–`650538`, `650541`–`650598`
     - `650700`–`650718`, `650720`–`650727`
     - `650901`–`650920`, `651652`–`651679`
     - `655000`–`655019`, `655021`–`655058`
   - Allowed PAN lengths: 16.
   - Allowed CVC lengths: 3.
   - Luhn check: required.
   - Precedence note: Elo precedes Visa (`4...`), Mastercard (`50...`), Discover (`65...`), and UnionPay (`627780...`).

6. **American Express** (`Cards\AmericanExpress`)
   - Metadata: type `"credit"`, name `"amex"`, brand `"American Express"`.
   - Prefix: starts with `34` or `37` followed by at least one ASCII digit (minimum three digits for prefix recognition).
   - Allowed PAN lengths: 15, 16.
   - Allowed CVC lengths: 4.
   - Luhn check: required.

7. **Diners Club International** (`Cards\DinersClub`)
   - Metadata: type `"credit"`, name `"dinersclub"`, brand `"Diners Club International"`.
   - Prefix: starts with `300`–`305`, `360`–`369`, or `380`–`389`, followed by at least one ASCII digit (minimum four digits for prefix recognition).
   - Allowed PAN lengths: 14.
   - Allowed CVC lengths: 3.
   - Luhn check: required.
   - Precedence note: Diners Club precedes Hipercard, so a 19-digit `3841...` candidate matches Diners Club during automatic detection and fails with a length error. Direct Hipercard validation still recognizes 19-digit `3841...`.

8. **Discover** (`Cards\Discovery`)
   - Metadata: type `"credit"`, name `"discover"`, brand `"Discover"`.
   - Prefix: starts with `6011`, `622126`, `622925`, `644`–`649`, or `65`.
   - Observed upstream quirk: only the two six-digit boundary prefixes `622126` and `622925` match Discover; intermediate `622127`–`622924` prefixes match UnionPay instead. This specification preserves the observed PHP verdicts.
   - Allowed PAN lengths: 16.
   - Allowed CVC lengths: 3.
   - Luhn check: required.

9. **JCB** (`Cards\Jcb`)
   - Metadata: type `"credit"`, name `"jcb"`, brand `"JCB"`.
   - Prefix: starts with `1800`, `2131`, or `35` followed by at least three ASCII digits (`35000`–`35999`).
   - Allowed PAN lengths: 16, 17, 18, 19.
   - Allowed CVC lengths: 3.
   - Luhn check: required.

10. **Hipercard** (`Cards\Hipercard`)
    - Metadata: type `"credit"`, name `"hipercard"`, brand `"Hipercard"`.
    - Prefix: `606282` immediately followed by at least ten ASCII digits, or `3841` immediately followed by at least fifteen ASCII digits.
    - Declared PAN lengths are 13, 16 and 19. A digit-only `606282…` input of fewer than 16 digits matches no brand. At 16 or 19 digits it reaches the checksum check. At 17, 18 or more than 19 digits it is recognized as Hipercard and fails with `length`. The `3841…` branch can validate a 19-digit PAN directly. In the factory Diners Club claims that input first. A 13-digit PAN can pass Hipercard's direct length check, but even with a valid checksum it then fails with `pattern`.
    - **Anchored rules (deliberate difference):** both prefix rules are tested at the start of the number. PHP's second rule matches anywhere in the string, so a longer number that merely contains `3841` followed by 15 digits is taken for Hipercard in PHP and fails on length. The port reports that no brand matches.
    - Allowed CVC lengths: 3.
    - Luhn check: required.

11. **Mastercard** (`Cards\Mastercard`)
    - Metadata: type `"credit"`, name `"mastercard"`, brand `"Mastercard"`.
    - Prefix: starts with `50`–`55`, `2221`–`2229`, `223`–`229`, `23`–`26`, `270`, `271`, or `2720`. In the factory, Dankort, Maestro and Elo can claim overlapping prefixes first.
    - Allowed PAN lengths: 16.
    - Allowed CVC lengths: 3.
    - Luhn check: required.

12. **UnionPay** (`Cards\UnionPay`)
    - Metadata: type `"credit"`, name `"unionpay"`, brand `"Union Pay"`.
    - Prefix: starts with `62`. The six-digit prefixes `622126` and `622925` are excluded even in direct validation. Elo claims `627780` first in the factory, while direct UnionPay validation also accepts that prefix.
    - Allowed PAN lengths: 16, 17, 18, 19.
    - Allowed CVC lengths: 3.
    - Luhn check: **disabled** (UnionPay numbers of valid prefix and length 16–19 pass regardless of Luhn check digit).

13. **Visa** (`Cards\Visa`)
    - Metadata: type `"credit"`, name `"visa"`, brand `"Visa"`.
    - Prefix: starts with `4` (checked after Visa Electron and Elo).
    - Allowed PAN lengths: 13, 16.
    - Allowed CVC lengths: 3.
    - Luhn check: required.

14. **Mir** (`Cards\Mir`)
    - Metadata: type `"credit"`, name `"mir"`, brand `"Mir"`.
    - Prefix: starts with `220`.
    - Allowed PAN lengths: 16.
    - Allowed CVC lengths: 3.
    - Luhn check: required.

15. **Troy** (`Cards\Troy`)
    - Metadata: type `"credit"`, name `"troy"`, brand `"Troy"`.
    - Prefix (observed upstream behaviour): starts with `9` **except** the six-digit prefixes `979200` and `979289`. Numbers starting with `979200` or `979289` are not matched, while other `9...` prefixes (such as `979202...`, `979211...`, `9000...`) match Troy and are validated for length 16 and Luhn checksum.
    - Allowed PAN lengths: 16.
    - Allowed CVC lengths: 3.
    - Luhn check: required.

### 3.2 Normalization and validation pipeline

#### Whitespace normalization (deliberate divergence from PHP in `Factory`)

- PHP strips the six ASCII whitespace bytes when validating a known brand. The factory first tries to recognize a brand in the submitted text. A leading space or a space inside the digits needed for recognition can cause PHP to miss a match or select a broader brand. For instance, a space between `40` and `26` can send a Visa Electron number to Visa.
- The port strips spaces, tabs, line feeds, carriage returns, vertical tabs and form feeds before recognition and before direct validation (ability `factory.whitespace`). Other bytes, including nonbreaking spaces, hyphens and NUL, remain in the input. If the factory can recognize the brand, those bytes cause a character error. If they prevent any match, it reports `card_not_found`.
- `conformance/fixtures/differences.json` records the affected cases.

#### Validation steps and ordering

When validating a candidate PAN against a known brand (direct brand validation):
1. Strip the six ASCII regex whitespace bytes.
2. If empty (or unset), fail with the empty/unset error. Note PHP nuance: PHP treats `"0"` as falsy and returns the unset error (`card.construct-and-state`); in direct validation `"0"` has length 1 and fails anyway, while in Rust/Go an immutable `Card` is never in an unset state and `"0"` fails on length (or card-not-found in factory).
3. Verify every remaining byte is an ASCII decimal digit (`'0'`..=`'9'`). Reject decimals (`"4.11..."`), scientific notation (`"4e11..."`), signs (`"+4..."`, `"-4..."`), hyphens, NBSP, NUL, and non-ASCII Unicode digits. Failure category: **invalid characters**.
4. Verify the digit count is in the brand's allowed length list. Failure category: **invalid length**.
5. If the brand requires a Luhn check, verify the ISO/IEC 7812-1 Annex B Luhn mod-10 checksum: moving right to left from the check digit (rightmost digit unchanged), double every second digit, subtract 9 if the doubled value exceeds 9, sum all resulting digits, and verify `sum % 10 == 0`. Failure category: **invalid checksum**.
6. Verify the normalized digit string matches the brand's prefix/pattern rule. Failure category: **invalid pattern**.

Note on automatic recognition (`Factory::makeFromNumber`):
- Accepts string or 64-bit integer input (in Laravel adapter, `InputValue::String` or `InputValue::Number` whose exact text parses via `InputNumber::as_i64()`). Non-string, non-integer inputs (null, float, bool, array, object) fail with **invalid input type** without panicking.
- Strips the six ASCII whitespace bytes (per `factory.whitespace` divergence), then selects the first matching built-in brand in priority order. If none matches, fails with **card not found**.
- Runs steps 3–5 for the matched brand (returning **invalid characters**, **invalid length**, or **invalid checksum**).

### 3.3 Immutable cards, custom card specs, and PHP structural divergences

- **`card.construct-and-state` (diverged):** In PHP, `new Visa()` creates an empty mutable card, `new Visa("0")` leaves it unset because `"0"` is falsy, and a failed `setCardNumber(...)` call with another brand's number that passes the digit, length and checksum steps before failing the brand-pattern step leaves the normalized digits stored on the instance, so a subsequent `isValidCardNumber()` returns `true`. The port uses immutable validated card values: construction either succeeds with a valid card or returns an error without mutating state.
- **`card.pattern-property` (diverged):** PHP exposes a public mutable static `$pattern` property on each card class. The port keeps built-in brand recognition rules immutable and supports custom brands through a typed specification API.
- **`card.marker-contract` (diverged):** PHP defines an empty `Contracts\CreditCard` marker interface. Rust represents cards directly via concrete types (`Brand`, `Card`, `CardSpec`).
- **`card.custom-implementation` (diverged):** PHP validates custom `Card` subclasses at runtime during construction (checking card type is `"debit"` or `"credit"`, non-empty string name, non-empty string pattern, non-empty array of number lengths, non-empty array of CVC lengths, boolean checksum flag — throwing `CreditCardTypeException`, `CreditCardNameException`, `CreditCardPatternException`, `CreditCardLengthException`, `CreditCardCvcException`, or `CreditCardChecksumException` respectively, without validating regex syntax, array element types, or brand display name). Rust validates custom card specifications through strongly typed fields (`CardType::Debit | Credit`, non-empty name, non-empty length slices, custom matcher/prefix predicate, bool checksum flag) checked at construction time. Each custom length list must be nonempty and contain positive integers. Use native string-length integers (`usize` in Rust, `int` in Go), with no separate package limit. PHP accepts nonempty lists containing zero or other values, but its strict length comparison only matches integer lengths, and it rejects empty input before comparing lengths. Use a custom specification in direct validation. Automatic recognition tries the 15 built-in brands.

### 3.4 Error categories and strict PAN/CVC redaction (`card.errors-redacted`)

PHP defines nine public exception classes under `LVR\CreditCard\Exceptions`:
- `CreditCardException` (base, also used for card-not-found, non-string input, and unset card number)
- `CreditCardCharactersException`
- `CreditCardLengthException`
- `CreditCardChecksumException`
- `CreditCardPatternException`
- `CreditCardTypeException`
- `CreditCardNameException`
- `CreditCardCvcException`
- `CreditCardExpirationDateException` (declared in PHP, never thrown by the package)

**Security divergence (mandatory):** PHP embeds the normalized card number inside the messages of `CreditCardCharactersException`, `CreditCardLengthException`, `CreditCardChecksumException`, and `CreditCardPatternException`. The port's `CreditCardError` (`#[non_exhaustive]`) maps these failure categories cleanly and **never** includes raw card numbers, normalized digits, or CVCs in `Display`, `Debug`, validation messages, or logs. Validated `Card` values and rule structs must likewise omit raw PANs and CVCs from `Debug` and `Display` output.

## 4. CVC validation

### 4.1 Standalone CVC length validation (`Card::isValidCvcLength`)

- Accepts a string or integer (`i64` in adapter inputs; Rust core takes `&str` plus an optional integer convenience if appropriate).
- Allowed lengths default to 3 and 4. A caller-supplied positive integer length can match any nonempty digit string of that length, with no package-imposed maximum. An empty length list always fails. A zero entry never matches because the code must contain at least one digit.
- Must consist strictly of ASCII decimal digits (`'0'`..=`'9'`) with no leading or trailing whitespace, newlines, signs (`+`/`-`), decimal points, or scientific notation (`1e3`).
- Leading zeros in strings are preserved (for example `"012"` has length 3 and is valid; integer `12` formats as `"12"`, length 2, invalid).
- Negative integers (for example `-12` -> `"-12"`) and non-string/non-integer types (float, bool, null, array) return `false`.

### 4.2 Brand-specific CVC validation (`Card::isValidCvc`)

- Validates the CVC using the same strict digit rules against the brand's allowed CVC lengths:
  - American Express: `[4]` only (`"1234"` valid, `"123"` invalid).
  - All other 14 built-in brands: `[3]` only (`"123"` valid, `"1234"` invalid).

## 5. Expiration date validation

### 5.1 Split year and month (`ExpirationDateValidator`)

Given `(year, month)` and the current date `(now_year, now_month)`:

The core takes text. The two Laravel rules and the fixture harness accept text or 64-bit integers for each argument and convert integers to decimal text. Both reject every float, including integral floats. The fixture harness uses the tagged input type even when a float is serialized as a whole number. A direct PHP call in strict mode raises a `TypeError` on a float or integer. A direct call in PHP's coercive mode converts both to text, so the float `2027.0` validates like the string `2027`. A null argument raises a `TypeError` in either mode.

1. **Trimming:**
   - PHP trims `" \t\n\r\0\x0B"` (spaces, tabs, CR, LF, NUL, vertical tab; notably **not** form feed `\f`) from both year and month.
   - **Port divergence (`expiration.year`, `expiration.month`):** Trim spaces, tabs, CR, LF, and vertical tab (`' '`, `\t`, `\n`, `\r`, `\x0b`), and **reject** leading, trailing, or interior ASCII NUL (`\0`) bytes as well as form feed (`\f`).
2. **Year parsing and century rule:**
   - Must be non-empty after trimming.
   - If the trimmed year has exact length 2 (two characters), prepend the two-digit century prefix of `now_year` (for example in 2026, `"26"` becomes `"2026"` and `"99"` becomes `"2099"`). Note that a 2-character non-digit like `"ab"` becomes `"20ab"` and fails the 4-digit check.
   - The resulting 4-character year must consist of four ASCII digits and begin with the same two-digit century prefix as `now_year` (in 2026, `2000`–`2099` pass the format check; `1999` and `2100` fail).
   - **Clock consistency divergence (`expiration.year`):** PHP uses the system clock's `date('Y')` for the century prefix while using `Carbon::now()` for the expiry comparison. The port uses a single clock (the injected civil date / `laravel::now()`) for both.
3. **Month parsing:**
   - Must be non-empty after trimming.
   - If trimmed month has length 1, left-pad with `'0'` (so `"1"` -> `"01"`, `"9"` -> `"09"`).
   - The padded value must be exactly two ASCII digits in `"01"`..=`"12"`. Rejects `""`, `"0"`, `"00"`, `"13"`, `"001"`, `"+1"`, `"-1"`, `"1.0"`, `"12s"`.
4. **Expiration boundary (`expiration.boundaries`):**
   - A card is valid through the final instant of its expiration month (`YYYY-MM-<last_day> 23:59:59.999999`) and invalid starting at `00:00:00` on the first day of the following month.
   - Mathematically, given a valid Gregorian `(exp_year, exp_month)` and `(now_year, now_month)` in the same calendar zone (UTC by default in `laravel-rust`), the card is not expired if and only if `(exp_year, exp_month) >= (now_year, now_month)`.
   - Must never overflow short months when today's day-of-month is 29, 30, or 31 (for example on `2026-01-29`, `2026-01-31`, `2026-03-31`, or leap-year `2028-01-31`).

### 5.2 Formatted expiration date (`CardExpirationDate`)

Given a format string `format`, a submitted `value`, and the current date `(now_year, now_month)`:

1. **Input type:** Only string values are accepted. A raw integer (such as JSON `203012` with format `"Ym"`), a float, a boolean, null or an array fails with the **format invalid** message. PHP behaves the same way: it compares the formatted date with the raw value, and a non-string never compares equal.
2. **Format string:** The format is a sequence of tokens and literal characters.
   - Supported tokens:
     - `Y`: a year of up to four digits. A formatted year always has four digits, so the round-trip check in step 4 accepts exactly four.
     - `y`: a two-digit year, mapped with PHP's pivot: `00`–`69` mean `2000`–`2069`, `70`–`99` mean `1970`–`1999`. This differs from the split validator: `"05/70"` with `"m/y"` is year 1970 and fails, while `ExpirationDateValidator("70", "05")` expands to 2070 and passes.
     - `m`: a two-digit month, `01`–`12`. `n`: a month without a leading zero, one or two digits, `1`–`12`.
     - `M`: the English three-letter month name (`Jan` … `Dec`), written exactly as PHP writes it. `F`: the English full month name (`January` … `December`), written exactly as PHP writes it. `F` does not accept an abbreviation.
     - `d`: a two-digit day, `01`–`31`. `j`: a day without a leading zero, one or two digits.
     - `H`, `i`, `s`: a two-digit hour (`00`–`23`), minute (`00`–`59`) and second (`00`–`59`), so formats such as `"Y-m-d H:i:s"` work.
     - A backslash followed by any byte: that byte as a literal. `Y\m` expects a literal `m` after the year; `Y\\m` expects a literal backslash and a numeric month after the year.
   - Any other byte that is not an ASCII letter is a literal and must match the value byte for byte. A space matches one space: not a tab, and not two spaces.
   - **Unsupported formats (deliberate difference):** a format that contains any other ASCII letter or digit (PHP's other `DateTime` tokens, such as `U`, `c`, `T` or `P`), one of the bytes `!`, `|`, `+`, `#`, `?` or `;`, or no token at all (empty, or literals only), is rejected: every value fails with the **format invalid** message. PHP accepts some of these formats, for example `c` and `U`. `differences.json` lists the affected cases.
3. **Parsing:**
   - Tokens read digits from left to right. Each takes as many digits as it can up to its width, without backtracking. With `"nY"`, `"12027"` reads month `12` and year `027`, which then fails the round-trip check; `"2026"` reads month `20`, which is out of range.
   - Every field must be in range, and together the fields must be a real calendar date. Month `00` or `13`, `2026-04-31`, `2027-02-29`, hour `24` and minute `60` are format invalid.
   - Missing components take the Unix epoch defaults `1970-01-01 00:00:00`, as observed in the PHP rule. With format `Y`, `2027` parses as January 2027. With format `n`, `12` parses as December 1970 and fails the expiry check.
   - The whole value must be consumed. Trailing characters are format invalid.
   - An empty or whitespace-only value is format invalid. So is a value with a NUL byte, a form feed, a vertical tab or a newline in it. PHP raises an uncaught `ValueError` for a NUL byte; the port returns the failure instead.
4. **Round-trip check:** Format the parsed date and time through the same format, padding a `Y` year to four digits even when it begins with zeros. The result must equal the value byte for byte; otherwise the value is format invalid. This rejects `"01/2027"` with `"n/Y"`, `"jan 30"` with `"M y"` (PHP writes `Jan`), `"2026-10-08"` with `"Y-m-j"`, `"10/2026 "` with `"m/Y"`, and `"12/2030 "` when the format has no trailing space.
5. **Expiry check:** Pass the parsed year and month to the split validator of 5.1.
   - Day and time affect parsing and round-trip equality. Expiry depends only on the month and year, so `2026-10-01` with format `Y-m-d` passes on 2026-10-08.
   - **Low four-digit years (deliberate difference):** `"0026-12"` with `"Y-m"` passes the round-trip check, because the year has four digits. PHP then passes the year on as an integer without leading zeros, so the split validator receives year `"26"` and expands it to 2026; `"0099-12"` passes as 2099 the same way. The port keeps the four-digit year and rejects both with the **expiration date invalid** message.
   - When the expiry check fails, the message is **expiration date invalid**, which is distinct from **format invalid**.

## 6. Laravel for Rust validation rules and messages

### 6.1 When the rules run

All five rules are non-implicit (`ValidationRule::implicit()` returns `false`), like PHP's `Illuminate\Contracts\Validation\Rule`. The framework decides whether to run them, with the same rules as Laravel PHP:

- An absent field: the rule does not run. With `required`, the field fails with the `required` message.
- A blank string (only spaces, tabs, newlines, carriage returns, vertical tabs or NUL bytes): the rule does not run. With `required`, the field fails with the `required` message. Laravel for Rust uses the same set.
- A string of any other characters, such as a no-break space: not blank. The rule runs and fails.
- `null`: PHP and Laravel for Rust runtime `Rules` run the custom rule on an explicit null unless the field is nullable. With `required`, the field receives the required message. A typed Laravel for Rust `Option` request field skips explicit null. The null-without-nullable fixture is checked against PHP for runtime rules, with a separate typed request regression for the recorded port verdict.
- An array or object: the rule runs and fails with its own message (`CardNumber` with the invalid-card message, the others with their single message).

The core functions are stricter: they reject empty, blank and non-text input directly.

### 6.2 All five rules

1. **`CardNumber`** (PHP: `LVR\CreditCard\CardNumber`)
   - Validates the field's value: a string, or an integer (`InputNumber::as_i64()`). A float, a boolean, an array, an object and a number outside the 64-bit range fail with the invalid-card message.
   - Emits three distinct failure messages matching PHP's failure categories:
     - Invalid length -> length message (`MSG_CARD_LENGTH_INVALID`).
     - Invalid checksum -> checksum message (`MSG_CARD_CHECKSUM_INVALID`).
     - Unknown brand / invalid characters / non-scalar / pattern error -> invalid card message (`MSG_CARD_INVALID`).
   - Stateless across calls: a rule instance reused after a failure reports the failure kind of the value it is checking now, never a stale one.

2. **`CardCvc`** (PHP: `LVR\CreditCard\CardCvc`)
   - Accepts either:
     - a sibling field name resolved via `Field::get` at validation time (ergonomic inside `#[validate(...)]` derive attributes, including nested structs and list items);
     - an explicit card number passed at construction time (must immediately resolve to brand / allowed CVC lengths or invalid-card sentinel so the rule **never** retains a raw PAN in memory or `Debug`);
     - or a known `Brand` directly.
   - Fails if the card number is missing, non-string/non-integer, or fails full card-number validation (prefix, digits, length, and Luhn checksum), or if the CVC value fails brand CVC validation.
   - Emits `MSG_CARD_CVC_INVALID`.

3. **`CardExpirationYear`** (PHP: `LVR\CreditCard\CardExpirationYear`)
   - Paired with a month via either a sibling field name (`Field::get`) or an explicit month value.
   - Accepts string or 64-bit integer (`InputNumber::as_i64()`) for both year and month; rejects all other types.
   - Reads the current date from the framework's clock with `laravel::time::today()`, as the framework's own date rules do, so a test freezes it with `Application::travel_to`. Like `laravel::now()`, it needs the application context that every request has.
   - Emits `MSG_CARD_EXPIRATION_YEAR_INVALID`.

4. **`CardExpirationMonth`** (PHP: `LVR\CreditCard\CardExpirationMonth`)
   - Paired with a year via either a sibling field name (`Field::get`) or an explicit year value.
   - Same input types, clock semantics, and validation rules as `CardExpirationYear`.
   - Emits `MSG_CARD_EXPIRATION_MONTH_INVALID`.

5. **`CardExpirationDate`** (PHP: `LVR\CreditCard\CardExpirationDate`)
   - Constructed with a PHP date format string (for example `"m/y"`, `"m/Y"`, `"Y-m"`).
   - Validates string input per Section 5.2, reading the current date as `CardExpirationYear` does.
   - Emits distinct messages for format errors (`MSG_CARD_EXPIRATION_DATE_FORMAT_INVALID`) versus expired/invalid dates (`MSG_CARD_EXPIRATION_DATE_INVALID`), stateless across calls (fixing PHP's sticky format-error message bug on reused rule instances).

### 6.3 Message keys and overrides (`rule.messages.translation`)

Export all nine public PHP translation-key constants verbatim (including the upstream spelling `MSG_CARD_PATTER_INVALID`, documented as never emitted by `CardNumber`):

- `MSG_CARD_INVALID = "validation.credit_card.card_invalid"`
- `MSG_CARD_PATTER_INVALID = "validation.credit_card.card_pattern_invalid"` (declared for PHP parity; never emitted)
- `MSG_CARD_LENGTH_INVALID = "validation.credit_card.card_length_invalid"`
- `MSG_CARD_CHECKSUM_INVALID = "validation.credit_card.card_checksum_invalid"`
- `MSG_CARD_CVC_INVALID = "validation.credit_card.card_cvc_invalid"`
- `MSG_CARD_EXPIRATION_YEAR_INVALID = "validation.credit_card.card_expiration_year_invalid"`
- `MSG_CARD_EXPIRATION_MONTH_INVALID = "validation.credit_card.card_expiration_month_invalid"`
- `MSG_CARD_EXPIRATION_DATE_INVALID = "validation.credit_card.card_expiration_date_invalid"`
- `MSG_CARD_EXPIRATION_DATE_FORMAT_INVALID = "validation.credit_card.card_expiration_date_format_invalid"`

Because `laravel-rust` `0.2` has no global `trans()` helper, rules default to clear human-readable English templates using `:attribute`, while offering:
- whole-rule override (`.message(...)` / `Rule::message(...)`), and
- per-category overrides on `CardNumber` (invalid / length / checksum) and `CardExpirationDate` (format / expired) so callers can emit either custom text or the exact `MSG_*` translation keys.

The default messages, one per failure kind. Both ports use the same texts, and `:attribute` is replaced by the framework:

| Failure kind | Message key | Default message |
| --- | --- | --- |
| Invalid card (unknown brand, invalid characters, wrong type) | `MSG_CARD_INVALID` | The :attribute is not a valid card number. |
| Invalid length | `MSG_CARD_LENGTH_INVALID` | The :attribute is not a valid card number length. |
| Invalid checksum | `MSG_CARD_CHECKSUM_INVALID` | The :attribute is not a valid card number (checksum). |
| Invalid CVC | `MSG_CARD_CVC_INVALID` | The :attribute is not a valid security code. |
| Invalid expiration year | `MSG_CARD_EXPIRATION_YEAR_INVALID` | The :attribute is not a valid expiration year. |
| Invalid expiration month | `MSG_CARD_EXPIRATION_MONTH_INVALID` | The :attribute is not a valid expiration month. |
| Expired or out-of-range expiration date | `MSG_CARD_EXPIRATION_DATE_INVALID` | The :attribute is not a valid expiration date. |
| Malformed expiration date | `MSG_CARD_EXPIRATION_DATE_FORMAT_INVALID` | The :attribute is not a valid date. |

PHP returns only the translation key and ships no translations, so an application that wants the keys can set them as the message overrides. A message never contains the submitted value.

### 6.4 Keeping card fields out of old input

When a browser form fails validation, Laravel for Rust redirects back and flashes the submitted input to the session as old input, as Laravel PHP does. By default it leaves out only the password fields. An application that accepts a card number or CVC in a browser form must name those fields with `Errors::dont_flash` in the closure it passes to `Application::configure().with_errors` (for example the paths `card_number` and `cvc`). Laravel for Rust 0.2 has this hook; the framework needs no change.

The package documents this next to its rules. Its integration test checks that a failed card form redirects back with the errors but without the card number or the CVC in the flashed input. The rules themselves never store or write input. A JSON request gets a `422` response with the field messages and never flashes input.

## 7. Conformance fixtures

The fixtures are in `conformance/fixtures/` and are shared with the Go port through `kit parity sync`. They are PHP's observed output for the inputs in `conformance/cases/`, never written by hand.

### 7.1 Files

- `manifest.json`: provenance (`format_version` 1, the generator, the full PHP version, the Composer package versions, and the century of the system clock during generation) and the list of files.
- `brands.json`, `factory.json`, `cvc.json`, `expiration.json`, `rules.json`, `recognition.json`: one file per group. Each has a `generated_by` header and a `cases` list. Each case repeats its `id`, `ability` and `op` and its `input`, and adds `php`, the observed output.
- `differences.json`: hand-maintained, the only file that is. It lists every case where the ports deliberately return something other than `php`, with what PHP returned, what the ports return, and why.

`[fixtures] count` in `parity.toml` is the number of cases across the six group files.

### 7.2 Values

A submitted value is tagged: `{"kind": "string", "value": "4111"}`, `{"kind": "int", "value": 123}`, `{"kind": "float", "value": 1.5}`, `{"kind": "bool", "value": true}`, `{"kind": "null"}`, or `{"kind": "array", "value": [...]}` with tagged items. An `int` is a 64-bit integer; a JSON number with a fraction or an exponent is a `float`. PHP writes an integral `float` without a fraction (for example, `2027.0` becomes `2027`). The fixture harness takes the type from `kind`.

`now`, when present, freezes the clock for that case at `YYYY-MM-DD HH:MM:SS` UTC. Cases without `now` do not depend on the clock.

### 7.3 Failure categories

Where PHP raised, the `php` object has `"ok": false` (or `"valid": false`, `"passes": false`) and an `error`:

| `error` | Meaning |
| --- | --- |
| `card_not_found` | Automatic recognition matched no brand. |
| `invalid_type` | The card number is neither a string nor an integer. |
| `empty` | No card number is set, or it is `"0"` or only whitespace. |
| `characters` | The number contains a byte that is not an ASCII digit. |
| `length` | The number of digits is not one the brand allows. For a custom card definition: the length list is missing. |
| `checksum` | The Luhn check failed. For a custom card definition: the checksum flag is missing. |
| `pattern` | Digits, length and checksum pass, but the number does not start with one of the brand's prefixes. |
| `type`, `name`, `cvc_config` | A custom card definition has no valid card type, name or CVC length list. |
| `php_value_error`, `php_type_error` | PHP raised an uncaught `ValueError` or `TypeError`. The ports return a validation failure instead. |

### 7.4 Operations

| `op` | Input | `php` |
| --- | --- | --- |
| `brand_metadata` | `brand`: one of the 15 brand keys | `type`, `name`, `brand`, `implements_contract`, `pattern_is_public_static` |
| `factory_make` | `value`: the card number | `ok: true` with `type`, `name`, `brand`; or `ok: false` with `error` |
| `card_direct` | `brand`, `value` | same as `factory_make`, for validation against that one brand |
| `card_construct_state` | `brand`, `mode` | `empty`: `is_valid_after` with `error`. `construct_arg` with `value`: `construct_ok` and `is_valid_after`, or `construct_ok: false` with `error`. `failed_pattern_retains_state` with `initial` and `second`: `second_error` (a category or `null`) and `is_valid_after`, plus `after_error` when the last check raised |
| `card_custom` | `mode` | `ok: true` with the definition's `type`, `name`, `brand`; or `ok: false` with `error` |
| `card_cvc_direct` | `brand` or `card_number`, and `cvc` | `valid` |
| `card_cvc_length` | `cvc`, optional `lengths` | `valid` |
| `expiration_validate` | `year`, `month`, `now` | `valid`, or `valid: false` with `error`. The ports reject a `float`, `bool` or `null` year or month: `valid` is `false` |
| `expiration_validate_coerced` | `year`, `month`, `now` | same as `expiration_validate`. PHP converts integers and floats to text in this call. The ports still reject floats based on the input tag |
| `rule_direct` | `rule`, `value`, `now` | `passes`, and `message`: the translation key PHP returned, or `null` when the value passed |
| `rule_reuse` | `rule`, `values` (a list), `now` | `steps`: `passes` and `message` after each value |
| `validator_make` | `data` (field to value), `rules` (field to a list of rule specs), `now` | `passes`, and `errors`: each failed field with its list of messages |
| `rule_constants` | none | the nine translation keys |

A rule spec is `{"rule": "card_number"}`; `{"rule": "card_cvc", "card_number": ...}`; `{"rule": "card_expiration_year", "month": ...}`; `{"rule": "card_expiration_month", "year": ...}`; `{"rule": "card_expiration_date", "format": "m/y"}`; or a framework rule, `{"rule": "required"}` or `{"rule": "nullable"}`.

### 7.5 Test card numbers

Every card number in the cases is synthetic: a brand prefix, zero padding (a few end in a small non-zero number instead) and a check digit computed with the public Luhn algorithm. None equals a number in the upstream's test files, and none is a real card number.

## 8. Provenance log

| Date | Role | Actor / Session | Notes |
| --- | --- | --- | --- |
| 2026-12-04 | Spec writer | Rust spec-writer session (`mcp:b5ef9b93-c2d5-4c8e-b6ba-73518f6de976`) | Read `laravel-validation-rules/credit-card@1.12.3` (`194f41f4fc7d8078e3c1dba84faa30bc9c9add13`, Apache-2.0) to author this prose specification, `design/threat-model.md`, the 42-row `parity.toml`, and `conformance/` synthetic cases + PHP-generated fixtures. Wrote no Rust implementation code. Deleted upstream checkouts after writing the spec. |
| 2026-12-04 | Plan reviewer | Codex `gpt-6.2-sol` (`xhigh`) | Reviewed coverage matrix completeness, brand precedence edge cases, expiration format semantics, security tier (`security_sensitive = true`), HTTP flashing boundary, and Apache-2.0 boundary. Findings folded into this specification and the scrubbed plan. |
| 2026-12-04 | Spec writer handover | Codex spec-writer session | Verified the follow-up cases against the pinned PHP runtime, clarified factory recognition, custom lengths, CVC, and expiration parsing, and regenerated the shared fixtures. Wrote no Rust or Go implementation code. |
| 2026-12-04 | Implementer | Codex session (`mcp:launch:5d3437b3a4386d9c71eefbd5c88280bddee55bdbf5003c9a715f3f4139118084`) | Started the Rust implementation from the prose specification and generated fixtures. Did not read the upstream PHP source or tests. |
| 2026-12-04 | Release audit | Codex `gpt-6.2-sol` (`xhigh`) | Cleared implementation `f7feacd` after verifying native custom-card defaults, all 830 fixture cases, workspace checks, packaging, and independent-implementation provenance. |
| 2026-12-04 | Security review | Codex `gpt-6.2-astra` (`xhigh`) | Cleared implementation `f7feacd` after reviewing PAN/CVC redaction, parser bounds, browser redirects and URL handling, and independent-implementation provenance. |
