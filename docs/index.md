# laravel-rust-credit-card

Validate credit card numbers, CVC codes, and expiration dates in Rust and Laravel for Rust with redacted errors.

Port of [laravel-validation-rules/credit-card](https://github.com/laravel-validation-rules/credit-card) 1.12.3. Use `laravel-rust-credit-card` for Laravel validation rules, or depend directly on `laravel-rust-credit-card-core` for zero-dependency validation with redacted errors that never include card data.

## Start

| If you want to… | Read |
| --- | --- |
| Install the crate and validate your first checkout form | [Getting started](getting-started.md) |

## Guides

| If you want to… | Read |
| --- | --- |
| Configure Laravel validation rules, custom messages and old-input exclusions | [Validation rules](rules.md) |
| Parse cards, check brands, build custom `CardSpec` types and check dates outside Laravel | [Framework-free validation](core.md) |

## Cookbook

| If you want to… | Read |
| --- | --- |
| Copy tested recipes for grouped PANs, required brands, custom specs, dates and browser checkouts | [Cookbook](cookbook.md) |

## Reference

| If you want to… | Read |
| --- | --- |
| Look up error types, brand lengths/CVC rules and fixes for common validation pitfalls | [Troubleshooting](troubleshooting.md) |

## Migrating

| If you want to… | Read |
| --- | --- |
| Map PHP `laravel-validation-rules/credit-card` classes and keys to Rust | [Migrating from PHP](migrating-from-php.md) |

Community package, not affiliated with Laravel.
