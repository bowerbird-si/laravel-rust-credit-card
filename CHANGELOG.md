# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

### Added

- The package scaffold.
- `design/SPEC.md`: the behaviour specification the implementation follows, written from public
  specifications and the PHP package's observed behaviour. The package is an independent
  implementation of an Apache-2.0 upstream.
- The threat model and the decision to implement independently.
- PHP parity fixtures: 587 cases run through laravel-validation-rules/credit-card 1.12.3, and the
  42-ability coverage matrix in `parity.toml`. No ability is implemented yet.
- A framework-free core for card brand recognition, PAN and CVC validation, custom card
  specifications, and expiration checks with an injected clock.
- Five Laravel for Rust validation rules, including sibling field lookup and customizable messages.
- Parser fuzz targets and a browser form test for excluding PANs and CVCs from old input.
