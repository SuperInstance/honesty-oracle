# RESULTS — honesty-oracle 0.1.0

Lane: grok9 oracle. Date: 2027-01-01.
PRE-REGISTRATION.md sha256
`b8728e87313721f3dc92ee141f01d59b3c377b76f706a5edd216057fb882c5fa`
(frozen 2027-01-01T03:48:13Z, before the first `cargo test`; unchanged
after the kill and the scale run).

Labels: `[measured]` read off a crate run or a frozen fixture;
`[verified-by-fetch]` live crates.io or GitHub read this session;
`[design]` a stipulation; `[inferred]` reasoned, not run.

The oracle was not retuned after any score. Scale-run findings,
including lexical negatives, are deliverables.

## Kill (frozen fixtures, T1–T6, no `--scale`)

| cell | result |
|---|---|
| scaffolding crates Flagged | **5/5** |
| e-process Clean | **1/1** |
| unknown acceptances | **0/1** |
| vacuous-headline | Flagged D1 |
| rate-without-denominator | Flagged T6 |
| T1 same-line on frozen interval-core | fires 1/1 |
| T1 on pairing-cross-row | fires 0/1 |

Per scaffolding crate, the named rule fired: interval-core T1,
determinism-harness T2, inverse-pull T3, udg-verifier T4,
weight-journal T5. [measured]

The rate-without-denominator fixture is the sentence
`We achieved 100% pass rates (0 exclusions).` [measured]

The unknown probe is a missing README path. Verdict Unknown. Unknown
is never Clean. [measured]

Run-1 pairing bug: T1 pairs `ops` and `containment_checked` only on
the same companion line. Frozen interval-core RESULTS still fires T1.
pairing-cross-row puts `ops=100000` and `containment_checked=10` on
different lines; T1 does not fire. [measured]

Python companion ledger row at 2027-01-01T04:05:35Z: scaffolding
Flagged 5/5, unknown over the eight-crate slice 0/8, ledger grew 1/1.
[measured]

`cargo test --locked`: 10 integration + 2 doctests = **12/12** on
stable rustc 1.99.1 and on rustc 1.70.0. [measured]

## Scale run (live estate, `--scale`, findings are deliverables)

Universe, frozen: 91 unique crates.io names in `docs/PUBLICATIONS.md`
at this worktree's freeze, plus `e-process` (absent from that ledger)
= **92** scored. Owner listing `user_id=398500` total **1180** is
context only. [verified-by-fetch]

Fetch law: User-Agent `nightshift-ledger`, 0.3 s spacing. A fetch
error is Unknown, never Clean.

### Pass 1 — crates.io README HTML

crates.io `/api/v1/crates/<name>/<ver>/readme` returned HTML, not
markdown. Pass 1 scored that HTML with the frozen rules. The oracle
was not retuned.

| verdict | count |
|---|---|
| Flagged | **12/92** |
| Clean | **79/92** |
| Unknown | **1/92** |

Unknown: `adoption-gate` crates.io API HTTP 404. [verified-by-fetch]

Flagged 12/92, with exact citations:

| crate | version | rule | citation |
|---|---|---|---|
| continuity-cert | 0.1.0 | G1 | `README.md:100: <code>Severed(NoEvidence)</code> -&gt; <code>Refuse(UncertifiedClaim)</code>;` |
| origin-receipt | 0.1.0 | G1 | `README.md:39: <code>Refuse(UncertifiedClaim)</code>.</li>` |
| relay-receipt | 0.2.1 | G1 | `README.md:38: <code>ViewFromNowhere</code> is <code>REFUSE-UNCERTIFIED-CLAIM</code> (a claim that rests on no` |
| polis-tick0 | 0.1.2 | D1 | lint Vacuous; scored HTML head `polis-tick0 — a small society that keeps its own books` |
| splat-lattice | 0.2.1 | G1 | `README.md:17: G(ℤ²) = 1/12 ≈ 0.083333 — 3.77% lower MSE (0.167 dB) at <em>identical density</em>,` |
| lean-export-shard | 0.1.3 | G2 | `README.md:58: <strong>1,598,150 of 2,314,919 declarations = 69.0%</strong> and declined at` |
| camel-guard | 0.1.1 | D1 | lint Vacuous; scored HTML head `camel-guard` |
| weight-journal | 0.1.2 | T5 | `README.md:3: encoding is detected by verification at the exact record index — measured: 18,413 of` |
| determinism-harness | 0.1.1 | T2, G2 | `README.md:4: anywhere in that log is caught and blamed on the exact step that owns it —` |
| polis-tick1 | 0.1.0 | D1 | lint Vacuous; scored HTML head `polis-tick1 — a small society that can quarrel again` |
| niche-lineage | 0.1.0 | D1 | lint Vacuous; scored HTML head `niche-lineage` |
| packaging-hygiene-lint | 0.1.3 | D1 | lint Vacuous; scored HTML head `packaging-hygiene-lint` |

Live frozen-kill crates on pass 1 HTML:

- interval-core 0.1.4 Clean. The live HTML prints
  `0 containment violations over the 16,161 ops where containment was checked`
  and `5,352/99,277 recorded ops were not containment-checked`. T1 does
  not fire. The frozen pre-0.1.3 fixture remains Flagged T1. [measured]
- udg-verifier 0.1.2 Clean. T4 is paragraph-scoped. The crates.io HTML
  blob keeps `2,072` in the same `\n\n` paragraph as
  `100,000/100,000 rejected` / `0 false accepts`, so T4 does not fire.
  [measured]
- e-process 0.1.4 Clean on pass 1 HTML. [measured]
- weight-journal 0.1.2 still Flagged T5. [measured]
- determinism-harness 0.1.1 still Flagged T2. [measured]

### Pass 2 — GitHub markdown, same frozen rules

Disclosed second observation. crates.io HTML is not the published
markdown. Pass 2 fetched GitHub `README.md` and scored it with the
same frozen `--scale` rules. Pass 1 numbers stay.

| verdict | count |
|---|---|
| Flagged | **35/92** |
| Clean | **54/92** |
| Unknown | **3/92** |

Unknown 3/92: `witness-receipt` GitHub README HTTP 0, `relay-receipt`
GitHub README HTTP 0, `adoption-gate` crates.io API HTTP 404.
crates.io `repository` for witness-receipt and relay-receipt is empty
(`null`). Pass 2 used that empty field, so the GitHub fetch never
started. [verified-by-fetch]

Flagged 35/92, with exact citations. The oracle detail is the firing
paragraph. The citation helper sometimes names a later line that
contains `certified` / `exactness` / `%`.

| crate | version | rule | citation |
|---|---|---|---|
| pose-band-cert | 0.1.1 | G1 | `README.md:4: quantised motion stream is **certified to stay inside a declared per-channel` |
| ternary-engine-q32 | 0.3.0 | G1 | `README.md:207: - **[design]** sigmoid/tanh are piecewise-linear approximations (max abs error ~1.2%` |
| clipspan | 0.1.2 | G1 | `README.md:10: The claim is *certified containment inside a declared band*. It is not` |
| continuity-cert | 0.1.0 | G1 | `README.md:105: `Severed(NoEvidence)` -> `Refuse(UncertifiedClaim)`;` |
| origin-receipt | 0.1.0 | G1 | `README.md:44: `Refuse(UncertifiedClaim)`.` |
| polis-tick0 | 0.1.2 | D1 | lint Vacuous |
| memory-lattice | 0.2.0 | G1 | `README.md:126: canonical receipt bytes. Certified erasure is a separate verdict:` |
| splat-lattice | 0.2.1 | G1 | `README.md:23: G(ℤ²) = 1/12 ≈ 0.083333 — 3.77% lower MSE (0.167 dB) at *identical density*,` |
| udg-verifier | 0.1.2 | T4 | `README.md:120: panics on the first false accept. Measured: 100,000/100,000 rejected,` |
| motion-replay-cert | 0.1.1 | G1 | `README.md:138: \| the programs differ and no bound was declared \| `REFUSE-UNCERTIFIED-CLAIM` \|` |
| lean-export-index | 0.1.6 | G1 | `README.md:61: # Reproduce con-ron's 69.0% accepted boundary as a calibrated arena-capacity prediction` |
| lean-export-shard | 0.1.3 | G2 | `README.md:59: **1,598,150 of 2,314,919 declarations = 69.0%** and declined at` |
| rational-rotations | 0.1.2 | G1 | `README.md:56: but not all angles — that is the honest price of exactness. In 3-D,` |
| pythagorean-hodograph | 0.2.2 | G1 | `README.md:3: Pythagorean-hodograph curves with **certified exactness**: planar and` |
| root-lattices | 0.1.3 | G1 | `README.md:66: see `lll-certified` for reduction; generic CVP is NP-hard and this crate` |
| factor-graph-core | 0.1.2 | G1 | `README.md:69: poses-only by design; `mpc-certified` covers box-QP control,` |
| deterministic-transcendental | 0.1.2 | G1 | `README.md:27: *exactness*. Nothing here proves or reproduces any theorem, and no simulation that uses it` |
| camel-guard | 0.1.1 | D1 | lint Vacuous |
| camel-cam-core | 0.1.4 | G1 | `README.md:79: - Not certified: tool radius, arcs and helices, 3D / B-rep / NURBS, robot IK, dynamics, material removal, controller post-processing.` |
| weight-journal | 0.1.2 | T5 | `README.md:4: encoding is detected by verification at the exact record index — measured: 18,413 of` |
| weight-audit-kit | 0.2.0 | G1 | `README.md:20: region can become a certified block, that a certified block can become a` |
| determinism-harness | 0.1.1 | T2, G2 | `README.md:9: mis-localized and 0 undetected faults across 6,000 whole-log mutations.` |
| verdict-weight | 0.1.1 | G1 | `README.md:15: edit can be certified. `verdict-weight` joins them: it takes the summary of` |
| fidelity-cert | 0.1.2 | G1 | `README.md:3: **Claim (falsifiable):** the certified interval for a quantized block` |
| interval-core | 0.1.4 | G1 | `README.md:4: determinism, not exactness.** 0-dependency, `#![no_std]`,` |
| exact-units | 0.1.2 | G1 | `README.md:26: `Quantity::convert_to_f64`) are approximate by construction. Exactness claims apply to` |
| polis-tick1 | 0.1.0 | D1 | lint Vacuous |
| mpc-certified | 0.1.1 | G1 | `README.md:1: # mpc-certified — receding-horizon control with a checkable solve` |
| dna-snap | 0.1.0 | G1 | `README.md:85: \| \| exactness \|` |
| niche-lineage | 0.1.0 | D1 | lint Vacuous |
| dianoia | 0.3.0 | G1 | `README.md:81: +33 (optimal +32), the sequence mind from 12.5% chance to ~44% accuracy` |
| proof-verification-receipt | 0.1.0 | G1 | `README.md:72: `UncertifiedClaim`.` |
| float-rounding-cert | 0.2.0 | G1 | `README.md:14: A kernel is certified against a **named spec**, never against the word` |
| packaging-hygiene-lint | 0.1.3 | D1 | lint Vacuous |
| e-process | 0.1.4 | G1 | `README.md:20: 2.00 dex at `ε = 0.01`, an in-distribution cost of 0.82% of final` |

Live frozen-kill crates on pass 2 markdown:

- interval-core 0.1.4 Flagged G1 on the opening paragraph
  `determinism, not exactness`. The same README prints
  `16,161` checked and `5,352/99,277` not checked, so T1 does not
  fire. G1 keys off the substring `exactness`. [measured]
- udg-verifier 0.1.2 Flagged T4. The mutation paragraph prints
  `100,000/100,000 rejected` and `0 false accepts` and names no
  valid-case denominator on that paragraph. [measured]
- e-process 0.1.4 Flagged G1 on the `0.82%` paragraph. The frozen
  e-process fixture remains Clean 1/1 on the kill battery, which does
  not run G1. [measured]
- weight-journal 0.1.2 Flagged T5. [measured]
- determinism-harness 0.1.1 Flagged T2 and G2. [measured]

### Pass 2 retry (disclosed; pass-2 headlines unchanged)

After pass 2, a retry guessed
`https://github.com/SuperInstance/<name>` because crates.io
`repository` was empty. Both READMEs returned HTTP 200.

| crate | version | verdict | rule | citation |
|---|---|---|---|---|
| witness-receipt | 0.1.0 | Flagged | G1 | `README.md:32: CouldNotLook / Refuse(UncertifiedClaim).` |
| relay-receipt | 0.2.1 | Flagged | G1 | `README.md:43: `ViewFromNowhere` is `REFUSE-UNCERTIFIED-CLAIM` (a claim that rests on no` |

Pass 2 headlines stay Flagged 35/92, Clean 54/92, Unknown 3/92. The
retry is a later observation, not a rewrite of the frozen pass.
[measured]

## Honest negatives (not retuned)

1. **G1 substring.** `has_success_adjective` matches `certified` inside
   `UncertifiedClaim`, `Not certified`, and `certified` used as a
   method name (`mpc-certified`, `lll-certified`). It matches
   `exactness` inside `not exactness`. Many of the 35/92 pass-2 flags
   are this lexical fire, not a hidden rate. [measured]
2. **G2 lexical companion counts.** lean-export-shard G2
   `skipped=18` is `number_after` walking from
   `blank_lines_skipped_in_validate_and_prefix_info` to the next
   integer `18` (`18 passed`). determinism-harness G2 `refused=10000`
   is `number_after` walking from the RESULTS header
   `Refused by the machine` to the next integer `10,000` (the
   localized payload-byte count). The T2 split on determinism-harness
   is a real companion omission; the G2 `refused=10000` grab is
   lexical. [measured]
3. **HTML adapter.** Pass 1 scored crates.io HTML. Tag soup changes
   paragraph breaks, so T4 on udg-verifier fires on markdown and not
   on HTML. [measured]
4. **Citation helper drift.** The helper's first matching line is not
   always the paragraph G1 scored. RESULTS quotes both. [measured]
5. **Live repair does not rewrite the kill.** interval-core 0.1.4 now
   prints both containment numbers. The frozen fixture remains the
   kill surface. [measured]
6. **Not a fleet verdict.** One README is one receipt. Counts remain
   crate self-reports. This crate does not re-run the scored crate's
   tests. [design]

## Gates

| gate | result |
|---|---|
| `cargo test --locked` stable 1.99.1 | 10 integration + 2 doctests, 0 failed |
| `cargo +1.70.0 test --locked` | same 12/12 |
| `cargo +1.101.0 clippy --all-targets --locked -- -D warnings` | clean |
| `cargo +1.101.0 fmt --check` | clean |
| lockfile | version 3, sha256 `e6990c0a962fb41125d80bbef55d4845251401547ed38b8a2423d3d4ecdcdbd8` |

MSRV lock-aside was not needed: cargo 1.70 read the v3 lock.
[measured]

Clippy 1.101 first failed on an unused `dv` in the bin self-test; the
repair renamed it `_dv`. `cargo +1.101.0 fmt` repaired formatting.
Both repairs were behavior-preserving. [measured]

Transitive lock: `honest-core` resolved to 0.1.4. Published
constraint-vacuity-lint 0.1.0 declares `honest-core` 0.1.2. Disclose.
[measured]

## Blast radius

constraint-vacuity-lint 0.1.0 scratch re-gate: 28 integration + 2
doctests = **30/30** on stable and on rustc 1.70.0. Clippy 1.101 and
fmt clean. crates.io reverse dependencies of constraint-vacuity-lint:
**0**. No published consumer to patch. Lint source was not changed.
[measured]

honesty-oracle itself is unpublished (crates.io HTTP 404 at freeze and
again before this note). [verified-by-fetch]

## What stayed [design]

- mpc-certified D2. Named in PRE-REGISTRATION as designed, not a kill
  cell.
- Walking all 1180 owner crates.
- Publishing. Root publishes.
- Repairing G1/G2 lexical limits. Findings stay; the freeze stays.
