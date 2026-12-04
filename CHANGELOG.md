# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-04

### Added

- A framework-free core for card brand recognition, PAN and CVC validation, custom card
  specifications, and expiration checks with an injected clock.
- Five Laravel for Rust validation rules with sibling field lookup and customizable messages.
- Conformance tests for 830 fixtures recorded from laravel-validation-rules/credit-card 1.12.3.
  The parity matrix records 30 covered abilities and 12 intentional differences.
- Three parser fuzz targets and browser form tests that verify card numbers and CVCs stay out of
  old input when the application configures its exclusions.
