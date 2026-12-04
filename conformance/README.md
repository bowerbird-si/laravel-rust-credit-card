# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
laravel-validation-rules/credit-card and writes what it observed to `fixtures/`. The Rust tests
compare the package's output with those fixtures. The Go port copies the same fixtures.

```text
conformance/
├── cases/       inputs, one case per call or scenario, each with a stable id
├── php/         the Composer project that pins laravel-validation-rules/credit-card 1.12.3
├── fixtures/    PHP's observed output, generated and committed, with provenance
└── generate.sh  the regeneration command named in parity.toml
```

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Never edit a fixture by hand, except `fixtures/differences.json`, which is maintained by hand. The
php-parity skill describes cases, diffs and differences from PHP.

## Who may do what

The upstream package is licensed under Apache-2.0, and this package is an independent
implementation (see `design/SPEC.md` and the Provenance section of the README). Only the spec
writer reads the upstream's source and tests, and only to write the spec and these cases.
Everyone else works from `design/SPEC.md`, the upstream's published documentation and the fixtures.

## Cases

Each file under `cases/` is one group: `brands`, `factory`, `cvc`, `expiration`, `recognition` and `rules`. A case
has:

- `id`: unique across every group, and shown when a test fails;
- `ability`: the id of the row in `parity.toml` the case is evidence for;
- `op`: what PHP is asked to do;
- `input`: the arguments. A submitted value is tagged with its type
  (`{"kind": "string", "value": "4111"}`, `int`, `float`, `bool`, `null`, `array`), because PHP
  treats each type differently. A case that depends on the clock has `now`, which freezes the clock
  at that UTC time.

`design/SPEC.md` section 7 lists every operation, its input and its output. A failure is recorded
as a category (`card_not_found`, `characters`, `length`, `checksum`, `pattern`, …), never as the
exception's text: the upstream's exception messages contain the card number, and that text must not
reach a fixture.

Every card number in a case is synthetic: a brand prefix, zero padding (a few end in a small non-zero
number instead), and a check digit computed with the public Luhn algorithm. The spec writer checked that
no card number in a case equals a number in the upstream's test files. None is real.

## Fixture count

`[fixtures] count` in `parity.toml` is the number of cases across the six group files, which is
also `case_count` in `fixtures/manifest.json`.

## Differences

`fixtures/differences.json` lists every case where the ports deliberately return something other
than what PHP returned, with the reason. Each entry names the case, the ability, what PHP returned
(`php`), what the ports return (`ports`, in the same shape as the fixture value, or `null` where
the ports have no equivalent result) and the reason. A `rust` field overrides the shared verdict
for Rust-only behavior. The README's "Differences from PHP" section
and the `reason` fields of `parity.toml` tell the same story.
