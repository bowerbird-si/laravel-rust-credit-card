# Migrating from PHP

This page lists each laravel-validation-rules/credit-card call and its Rust equivalent, for code moving from PHP.

| PHP | Rust |
| --- | --- |

## Input differences

- A custom card specification requires nonempty PAN and CVC length lists containing positive
  integers. There is no package-imposed maximum.
- Split expiration validation accepts text and integers. The Laravel rules reject floats in both
  languages. A direct, coercive PHP call can also accept integral floats.
- A formatted expiration date preserves its parsed four-digit year. For example, PHP can
  reinterpret the year in `0026-12` as 2026 after parsing. The port treats year 0026 as outside
  the accepted range and reports an invalid expiration date.
