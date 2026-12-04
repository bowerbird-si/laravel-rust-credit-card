# Getting started

Install the adapter to add card number, security code, and expiration checks to a Laravel for Rust request.

```toml
[dependencies]
laravel-rust = { version = "0.2", default-features = false }
laravel-rust-credit-card = "0.1"
```

Add the [validation rules](rules.md) to your request. For validation outside a Laravel application,
use the [framework-free core](core.md).
