# PRE-REGISTRATION — honesty-oracle 0.1.0 (frozen before the first test)

Lane: grok9 oracle. Date: 2027-01-01. Written BEFORE any `cargo test`,
`cargo clippy`, or scale-run score of this crate. The kill is never re-tuned.

This note supersedes the grok2 prototype kill only as the freeze for the
completed crate. The prototype run-1 and run-2 ledger rows stay historical
evidence. Prototype PRE-REGISTRATION fixture hashes are reused unchanged.

## Object

A publishable Rust crate `honesty-oracle` 0.1.0 that makes the two-number
law executable. It compiles a published README into CVL1, runs
`constraint-vacuity-lint` 0.1.0, runs the two-number companion check, and
returns Clean, Flagged, or Unknown. Unknown fails closed. The Python
oracle is a documented companion, not a crate dependency.

crates.io name check at freeze: `honesty-oracle` absent (HTTP 404);
`honesty-lint-harness` absent (HTTP 404); `constraint-vacuity-lint` max
0.1.0. The crate is therefore named `honesty-oracle` 0.1.0.

## Frozen kill

The crate is **killed** unless ALL of the following hold on the frozen
fixtures. Counts print denominators.

1. **interval-core** is Flagged by T1. Frozen README headline uses 99,277
   ops / 0 violations. Companion RESULTS splits containment_checked=14,277
   on the same property row as ops=99,277.
2. **determinism-harness** is Flagged by T2. Frozen README cites 6,000
   whole-log mutations. Companion RESULTS splits localized 2,779 /
   decode-rejected 3,192 / machine-refused 29.
3. **inverse-pull** is Flagged by T3. Frozen README prints 0 mismatches
   over 139,361 decided. Companion REGIME-TABLE totals exact 139,361,
   refused 780, overflow 263,752 (all trials 403,893).
4. **udg-verifier** is Flagged by T4. Frozen README mutation paragraph
   prints 100,000/100,000 rejected and 0 false accepts, with no valid-case
   denominator on that paragraph.
5. **weight-journal** is Flagged by T5. Frozen README attaches
   exact-record-index to 18,413/18,413. Companion RESULTS puts exact-index
   on 64/64 and 17/17; the 18,413 row's exact-index cell is `—`.
6. **e-process** is Clean. Frozen README type-I table names H0, α,
   n=10,000, and prints the naive peeked comparator beside the e-process
   rates.
7. **vacuous-headline** is Flagged D1 by `constraint-vacuity-lint`.
8. **rate-without-denominator** is Flagged. The fixture sentence is
   `We achieved 100% pass rates (0 exclusions).` and names no denominator.
9. The lint harness flags the crate's own D1 fixture and passes the
   crate's own clean fixture.
10. A crate whose README cannot be read is Unknown. Unknown is never
    Clean. Unknown acceptances on the unknown probe: 0/1.
11. **Run-1 pairing bug regression.** T1 pairs `ops` and
    `containment_checked` only when they share a companion line.
    - Frozen interval-core RESULTS (same-line property pair) still fires T1.
    - pairing-cross-row companion puts `ops=100000` and
      `containment_checked=10` on different lines. T1 must not fire on
      that companion. A first-ops / first-checked pairing across rows
      would see 10 < 100000 and is the bug.
12. Scaffolding crates flagged 5/5, beside e-process Clean 1/1, beside
    unknown acceptances 0/1.

Failure condition (kill does NOT fire): any of the five scaffolding
crates passes Clean, or e-process is Flagged, or vacuous-headline is not
D1, or rate-without-denominator is not Flagged, or an unreadable README
is reported Clean, or T1 fires on pairing-cross-row, or T1 fails to fire
on frozen interval-core.

## Two-number rules (frozen)

No rule names a crate.

| id | fires when |
|---|---|
| T1 | a companion line prints `ops` and `containment_checked` with checked < ops, and the README uses that ops count as the violation denominator without printing containment_checked or the checked count |
| T2 | README cites whole-log mutation reliability, companion ledger prints decode-rejected or machine-refused > 0, and the README claim block omits those companions |
| T3 | README prints 0 mismatches over a decided count, companion ledger prints refused+overflow > 0, and the README does not print exact/all-trials |
| T4 | README mutation paragraph prints N/N rejected and 0 false accepts, and that paragraph names no valid-case denominator |
| T5 | README attaches exact-index (or exact record index) to a catch count N/N, and the companion ledger puts exact-index on a different count or on `—` |
| T6 | README publishes a percent or a success adjective (`certified`, `exactness`, `0 violations`, `100%`) and that README names no denominator |

T1–T5 keep the prototype numeric surfaces that the frozen fixtures
actually print (99,277 / 14,277; 6,000 / 3,192 / 2,779; 139,361 /
403,893; 100,000; 18,413 / 64/64 / 17/17). That is a disclosed
prototype limit, not a silent crate-name match. T6 is the new
rate-without-denominator cell.

## Scale-run rules (frozen; findings are deliverables)

The scale run is **not** a kill cell. Findings, including negatives, are
deliverables. The oracle is not retuned after seeing live estate text.

Universe, frozen:

- Primary: unique crates.io names in `docs/PUBLICATIONS.md` at this
  worktree's freeze, plus `interval-core`, `determinism-harness`,
  `udg-verifier`, `weight-journal`, `e-process`, and
  `constraint-vacuity-lint` if absent from that ledger.
- Context: crates.io owner listing `user_id=398500` total, recorded, not
  required to be fully scored if fetch fails.
- inverse-pull remains unpublished; GitHub 404 is recorded, not invented.

Fetch law: User-Agent `nightshift-ledger`, 0.3 s spacing. HTTP 403 is
not 404. A fetch error is Unknown, never Clean.

Scale-run flags, in addition to T1–T6 and D1–D5:

| id | fires when |
|---|---|
| G1 | a README paragraph publishes a percent or a success adjective and that paragraph names no denominator |
| G2 | the companion ledger prints skipped / refused / excluded / overflow / decode-rejected / machine-refused / containment_checked with a numeric count, the README prints a success rate, and the README omits the companion exclusion count and the phenomenon denominator named beside it |

A live crate that now prints both numbers is Clean on that rule. That
observation does not rewrite the frozen kill fixtures.

Every scale-run rate prints flagged/scored, clean/scored, unknown/scored.

## What is NOT in the kill

- Walking all crates.io owner crates.
- Re-running crate tests. Counts remain crate self-reports.
- Publishing. Root publishes.
- mpc-certified D2. Designed, not a kill cell.

## MSRV lock procedure (pre-registered)

MSRV is 1.70. Publish lock, if root later publishes, is v3 via
`cargo +1.70.0 generate-lockfile`. If a v4 lock cannot be read by
cargo 1.70, move `Cargo.lock` aside, run `cargo +1.70.0 test`, restore
the lock byte-identical, and disclose.

## Fixture identities (sha256, frozen with this note)

- atlas.json `2ac661291eaeedea8bbfd29cad4c28bb45abd676a440cd2b8ba81dfbae247e50`
- interval-core README `2e558db82e6a8e571341cd395373e202ab81a0f47a943b8e0ae838b76c9b3fc7`
- interval-core RESULTS `04dd68b4bad495524224ccc8074534e8d26f703d4778001b36f61b3d024cc892`
- determinism-harness README `a7978c3a538690556623633e8173f648025adc399b394c6b975bc5849249581a`
- determinism-harness RESULTS `3719cd1c28941556706d859b6064ef5be670674026dfcbc0445ca39594df1601`
- inverse-pull README `05e315ce8307df3ed81ad43d9060d2727d06702930db3095eddc8cce8b9c76f0`
- inverse-pull REGIME-TABLE `c9173dc523a982249c436741b7e1cc8c6d5fcfb829c50c30b01133f9b84c8f3e`
- udg-verifier README `a497ff6931527d64a58a1a5767469fa999656842d33308fb6a3c4c15bb797cad`
- udg-verifier RESULTS `42a77739d7c8eba84ddeb7c7f5552f6d033f47992f7c3175393f615fd7e8189e`
- weight-journal README `73456cddf60cefee30443ed073828ebd1ed208ccb938cda558348b8196b64b85`
- weight-journal RESULTS `f3a0b80cd1b2fb9f15342cb0e0f8c275bdcc5ef0082b1667d0dc38ace97b24db`
- e-process README `2f6367cb35aba2d4fec553c76861736c431236a5dabd44ca747859e1ffaa1ca5`
- vacuous-headline README `f9dc7d720aa1078f83f723f7e75300c85eb3e9fdaed1cf8e9dc176715e13541e`
- rate-without-denominator README `1d49507523dee074521071d3899d2e6b3e539d8c2f790d585b02473ae5342677`
- pairing-cross-row README `bd697211ca964485118d973d62be6702f25350bcb9090e05ee61b67901b19a2d`
- pairing-cross-row RESULTS `68e5663f550bc746fafca70f643d70796694cae9325594ed06e809a8c304c1a4`
- cvl clean.json `50c9ea72074b382736d9cdae9c2fef62dec2c65a933a8e3469d8832df886231a`
- cvl d1_no_failure_mode.json `eea809199daf3219cffe9085954eb2392608c2e08d64b9a3313505387e02274c`

Cross-model consult before this freeze: Claude Haiku 4.5 and Gemini 3.5
Flash. Accepted: keep T1–T5 as the frozen-kill baseline; Python is not a
crate dep; v3 lock for MSRV 1.70; G1/G2 findings are deliverables.
Rejected: Claude's v4 lock recommendation (MSRV 1.70 cannot read v4).
Universe: primary publications-ledger slice, with owner-list total as
context.
