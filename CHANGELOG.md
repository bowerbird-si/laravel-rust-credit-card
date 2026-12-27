# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.5.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.4
Update both dependencies if you use the Laravel adapter.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-credit-card = "0.4"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-credit-card = "0.5"
```

If you use only `laravel-rust-credit-card-core`, update it to `"0.5"`. The core crate remains independent of Laravel.

## [0.4.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.3

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-credit-card = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-credit-card = "0.4"
```

If you use only `laravel-rust-credit-card-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).
- Framework 0.4 compatibility: fix: migrate InputValue pattern matches to accessor methods.

### Migration from 0.2

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-credit-card = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-credit-card = "0.3"
```

If you use only `laravel-rust-credit-card-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-11

Requires `laravel-rust` 0.3 (was 0.2).

### Changed

- **Breaking:** requires `laravel-rust` 0.3 (was 0.2).

### Added

- Four PHP parity fixtures cover boundary values around Elo and Troy card prefixes.

### Security

- Updated the locked `serde_json` dependency for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

### Migration from 0.1

Before

```toml
[dependencies]
laravel-rust = { version = "0.2", default-features = false }
laravel-rust-credit-card = "0.1"
```

After

```toml
[dependencies]
laravel-rust = { version = "0.3", default-features = false }
laravel-rust-credit-card = "0.2"
```

The validation rules and their configuration are unchanged.

## [0.1.0] - 2026-12-04

### Added

- A framework-free core for card brand recognition, PAN and CVC validation, custom card
  specifications, and expiration checks with an injected clock.
- Five Laravel for Rust validation rules with sibling field lookup and customizable messages.
- Conformance tests for 830 fixtures recorded from laravel-validation-rules/credit-card 1.12.3.
  The parity matrix records 30 covered abilities and 12 intentional differences.
- Three parser fuzz targets and browser form tests that verify card numbers and CVCs stay out of
  old input when the application configures its exclusions.
