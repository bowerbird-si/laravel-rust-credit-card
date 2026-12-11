# Threat model

This document describes the security boundaries, threats, and mitigations for `laravel-rust-credit-card` (`security_sensitive = true`). Credit card numbers (PANs) and card verification codes (CVCs) are sensitive payment data regulated under PCI-DSS; validation libraries must handle untrusted input safely without leaking secrets or enabling denial of service.

## 1. Assets and sensitivity

- **Primary Account Numbers (PANs):** Sensitive cardholder data. Must never appear in logs, error messages, `Debug` or `Display` output, panics, or flashed session data.
- **Card Verification Codes (CVCs / CVVs):** Sensitive authentication data that must never be stored, logged, cached, or echoed in diagnostics or rule state.
- **Expiration dates:** Submitted alongside PANs in untrusted request payloads; parsing untrusted date strings must not panic or allocate memory in proportion to the submitted value.

## 2. Trust boundaries and entry points

1. **Untrusted request input** entering `CardNumber`, `CardCvc`, `CardExpirationYear`, `CardExpirationMonth`, and `CardExpirationDate` validation rules (JSON or form-encoded POST bodies — potentially arbitrary strings, deeply nested structures, control characters, NUL bytes, oversized payloads, non-ASCII text, floats, or out-of-range integers).
2. **Direct core API callers** passing untrusted strings to brand recognition, Luhn checks, CVC checks, and expiration validators.
3. **Trusted configuration** includes format strings passed to `CardExpirationDate` and custom PAN prefixes. Configure them in application code and keep them independent of request input.
4. **Laravel HTTP response path** when validation fails on a payment form request.

## 3. Threats and mitigations

### T1. PAN or CVC leakage in error messages, diagnostics, or logs

- **Risk:** Upstream PHP embeds normalized PANs in `CreditCardCharactersException`, `CreditCardLengthException`, `CreditCardChecksumException`, and `CreditCardPatternException` messages, which routinely propagate into application logs, Sentry/OTel traces, and HTTP error responses.
- **Mitigation:**
  - `CreditCardError` carries structured enum variants only; `Display` and `Debug` never contain input digits or substrings.
  - Validated `Card` values retain only the built-in brand. The five Laravel rule structs omit their
    configuration fields in `Debug`.
  - `CardCvc` resolves explicit card-number constructor inputs immediately to brand / allowed CVC length metadata and discards the PAN so no raw PAN stays in memory on the rule instance.
  - No runtime logging sites. Privacy tests check diagnostic formatting and HTTP responses.

### T2. Sensitive input flashed as old input on a browser validation redirect

- **Risk:** When a browser (non-JSON) form fails validation on a route with a session, Laravel for Rust redirects back and flashes the submitted input to the session. By default it leaves out only the password fields, so a card number and CVC posted by a browser form would sit in the session store.
- **Mitigation:**
  - In Laravel for Rust 0.3, the application controls old-input exclusions: `Errors::dont_flash` names the fields that are never flashed. The package documents exact names for scalar fields and the entire collection path for a variable-length card list.
  - An integration test in the adapter checks the documented setup: a failed card form redirects back with the errors, and the flashed input contains neither the card number nor the CVC.
  - The rules never write input anywhere, and a JSON request gets a `422` response without flashed input.
  - The package cannot register fields on the application's behalf, in either framework; this is a documented setup step, not a framework gap.

### Browser URL retention

Applications must submit the PAN and CVC in POST bodies and keep them out of URLs and query strings.
Laravel for Rust 0.3 can store the full URL from a GET request in the session's previous URL.
The old input exclusions do not apply to that URL.

### T3. Denial of service (ReDoS, panics, integer overflow, memory exhaustion)

- **Risk:** Untrusted PANs, CVCs, or expiration strings could trigger backtracking regexes, UTF-8 boundary slicing panics, integer overflow on oversized JSON numbers, or unbounded allocations.
- **Mitigation:**
  - `#![forbid(unsafe_code)]`, `clippy::unwrap_used = "deny"`, `clippy::expect_used = "deny"` across all library crates.
  - Implement brand prefix matching with deterministic linear-time byte/prefix checks — no backtracking regex engine.
  - Stream PAN normalization into a fixed 19-byte prefix buffer and two running checksum sums.
    The parser checks remaining bytes for invalid characters before reporting a length failure.
  - Built-in PANs accept up to 19 digits and built-in CVCs up to 4. A CVC with a disallowed byte
    length is rejected before scanning its digits.
  - Compile the trusted format once in linear time. Each parse uses working memory bounded by the compiled format. Custom prefix validation can scan the input once per configured prefix.
  - Parse JSON integer inputs with `InputNumber::as_i64()`, rejecting out-of-range integers and floating-point values cleanly.
  - Provide `cargo-fuzz` targets with committed corpora for every parser of untrusted input:
    1. PAN recognition and validation parser;
    2. CVC validation parser;
    3. Expiration year/month and formatted expiration date parser (fuzzing both input values and format strings).

### T4. Validation bypass via malformed inputs, NUL bytes, or clock/calendar bugs

- **Risk:**
  - NUL bytes or control characters could truncate strings or trigger uncaught errors (as PHP's `ValueError` on NUL in `CardExpirationDate` and NUL stripping in `trim()`).
  - Scientific notation (`4e15`) or decimal strings (`4.111...`) could bypass numeric checks.
  - End-of-month rollover (for example validating February on January 31) or stale mutable error messages on reused rule instances could falsely reject valid cards or report misleading errors.
  - Mixed system/test clocks could break expiration boundaries near century transitions or in tests.
- **Mitigation:**
  - Reject unrecognized types, non-ASCII digits, embedded NULs, and unsupported format specifiers. PAN and split date fields handle only the ASCII whitespace defined in the specification.
  - Reject raw integers in `CardExpirationDate`, enforce strict Gregorian date validity and byte-exact round-trip format matching.
  - Use a single clock source (`laravel::now()` or caller-supplied civil date) and stateless validation rules.
  - Maintain parity fixtures covering all 15 brands, length boundaries, date rollovers, and invalid input types.

### T5. Supply-chain and memory safety

- **Mitigation:**
  - `laravel-rust-credit-card-core` has zero runtime dependencies.
  - `cargo-deny` (advisories, licences, bans, sources) runs in `scripts/kit ci` and the kit's central daily run.
  - No network calls, no telemetry, no filesystem access, no unsafe code.

## 4. Residual risks and non-goals

- Format/Luhn/expiry validation proves syntactic plausibility only; it does not verify that a card account exists, is active, has funds, or matches the cardholder's CVC with the issuer.
- Applications subject to PCI-DSS should minimize cardholder data scope (for example via client-side tokenization) rather than handling raw PANs/CVCs on application servers unnecessarily.
- UnionPay deliberately omits Luhn verification to match `laravel-validation-rules/credit-card` `1.12.3`; callers requiring strict Luhn on UnionPay should document or enforce an additional check.
