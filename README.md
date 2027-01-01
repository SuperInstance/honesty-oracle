# honesty-oracle

A published rate that hides its denominator is not a certificate.

`honesty-oracle` reads a crate README and, when present, its RESULTS or
REGIME-TABLE. It compiles the published claims into CVL1, runs
[`constraint-vacuity-lint`](https://crates.io/crates/constraint-vacuity-lint)
0.1.0, and checks the two-number law: the numerator and the denominator
are events of the claimed object, and refused, skipped, or excluded
trials are printed beside the metric. Both numbers, or neither.

The answer is Clean, Flagged, or Unknown. Unknown is never Clean.

## What it flags

| rule | fires when |
|---|---|
| T1 | a companion line prints `ops` and `containment_checked` with checked < ops, and the README uses the ops count without the checked count |
| T2 | the README cites whole-log mutation reliability and omits the companion decode-rejected / machine-refused split |
| T3 | the README prints 0 mismatches over a decided count and omits exact/all-trials |
| T4 | a mutation paragraph prints N/N rejected and 0 false accepts with no valid-case denominator on that paragraph |
| T5 | the README attaches exact-index localization to a catch count the companion ledger does not localize |
| T6 | the README publishes a percent or a success adjective and names no denominator |
| D1–D5 | `constraint-vacuity-lint` finds a vacuous prohibition in the CVL1 adapter |

T1 pairs `ops` and `containment_checked` only when they share a companion
line. Pairing the first `ops` with the first `containment_checked` across
rows is the run-1 bug; it is regression-covered.

## Use

```rust
use honesty_oracle::{score_texts, Verdict};

let readme = "We achieved 100% pass rates (0 exclusions).";
let score = score_texts(readme, "", false);
assert_eq!(score.verdict, Verdict::Flagged);
```

```text
honesty-oracle score --readme README.md --results RESULTS.md
honesty-oracle lint-cvl claim.cvl1.json
honesty-oracle self-test --clean fixtures/cvl/clean.json --d1 fixtures/cvl/d1_no_failure_mode.json
```

`--scale` adds G1 (paragraph-scoped rate without a denominator) and G2
(companion exclusion count omitted from a README success rate). Scale-run
findings are deliverables. The kill fixtures are frozen. Measured kill
and scale-run numbers live in `RESULTS.md`.

## Companion

The Python walk in `python/oracle.py` is a documented companion. It is
not a crate dependency. The crate composes `constraint-vacuity-lint`
0.1.0 by registry version and has no third-party dependencies.

## Limits

- Counts remain crate self-reports. This crate does not re-run tests.
- T1–T5 still key off the numeric surfaces the frozen scaffolding
  fixtures print. That limit is disclosed in `DESIGN.md`.
- inverse-pull is unpublished; GitHub returned HTTP 404 at the prototype
  freeze.
- Not a fleet verdict. One README is one receipt.

MSRV 1.70. `#![forbid(unsafe_code)]`. License: MIT OR Apache-2.0.
