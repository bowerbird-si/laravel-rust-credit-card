# 0001: Independent implementation of an Apache-2.0 package

- **Status:** accepted
- **Date:** 2026-12-04

## Context

`laravel-validation-rules/credit-card` `1.12.3` is licensed under the Apache-2.0 licence. Every package
in this organisation ships under plain MIT. `STANDARDS.md` section 2 (package kit `kit-v0.2.4`) says a
port of a non-MIT-style upstream never copies, translates or adapts upstream code or data: it is an
independent implementation, written from public specifications and from the PHP package's observed
behaviour.

The Rust and Go ports of this package are built in tandem. One set of PHP parity fixtures serves both,
and their ability ids are shared.

## Decision

1. The port is an independent implementation. The work is split between two sessions that share no
   working context, as the `port-package` skill describes:
   - a **spec writer**, which may read the upstream source and wrote `design/SPEC.md`, the threat
     model, the coverage matrix and the conformance cases and fixtures;
   - an **implementer**, which never reads the upstream source or tests and works from
     `design/SPEC.md`, the public specifications, the upstream README and the fixtures.
2. `design/SPEC.md` is prose. It carries no code, no upstream regular expressions, no copied tables and
   no private member names from the upstream. Brand ranges are described as published issuer
   identification number ranges and as observed behaviour.
3. Conformance cases use well-known public test numbers or freshly generated synthetic Luhn numbers,
   never numbers copied from the upstream test suite.
4. Fixtures record observed output only: booleans, metadata strings, failure categories and message
   keys. They never record the upstream's exception text, which embeds card numbers.
5. An earlier planning document, the Linear document "Credit card: plan", once quoted upstream regular
   expressions and private member names. It was scrubbed and now carries a notice. Implementers work
   from `design/SPEC.md` only, never from that document or its history.

## Consequences

- The README needs a `Provenance` section, and `NOTICE` must say the port is an independent
  implementation that contains no code from the upstream. `oss-check` enforces both.
- Before a release, a provenance review checks the code, the fixtures and every shipped file for
  anything copied from the upstream. `design/SPEC.md` ends with a log of who wrote the spec, who
  implemented, and any handover.
- Where the upstream's behaviour is a security or correctness defect (card numbers in error text,
  inconsistent whitespace handling, mixed clocks), the port differs on purpose and records the
  difference in `parity.toml` and the README's "Differences from PHP".
- A new upstream release is read only by the spec writer, who updates `design/SPEC.md` and the cases.
