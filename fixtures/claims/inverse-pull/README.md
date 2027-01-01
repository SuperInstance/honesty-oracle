# inverse-pull

The inverse-pull query engine for cut-and-project quasilattices, rebuilt under
house arithmetic law from the reference spec
(`.research-cache/algebraic-ai/src-inverse-pull.md`) as spike **P0.2** of the
algebraic-AI program. A physical query is lifted into Z^N, its 3^N immediate
ternary neighbors are deflated G generations through the exact inverse
companion (zero division, |c0| = 1), and the perpendicular shadow is tested
against the acceptance window in checked Q32.32 — with a **typed refusal band**
near the window boundary, which the reference lacks.

`no_std` core, `#![forbid(unsafe_code)]`, zero third-party dependencies,
edition 2021, MSRV 1.70. `publish = false`. The Q32.32 type and the 2-bit trit
packing are minimal in-crate reimplementations of the published
`ternary-engine-q32` 0.1.0 conventions (parity notes in `src/q32.rs` and
`src/ternary.rs`); **no path deps**. The published crate wraps; this crate
checks.

## Regime table (the deliverable)

Full measured grid: **[REGIME-TABLE.md](REGIME-TABLE.md)** — 748 rows,
λ ∈ {φ, φ², silver = 1+√2, plastic (D=3)}, limb ∈ {i32, i64},
g ∈ 2..max(formula g_max, measured wrap)+1. Reproduce:
`cargo run --release --example regime`. Headlines:

| λ | limb | formula g_max | measured wrap (typed, unit-lift deflate) | raw-flip onset (margin 0) | guarded true-flip onset | first typed overflow |
|---|---|---|---|---|---|---|
| φ | i32 | 46 | **45** | 24 | 42 | 22 |
| φ | i64 | 92 | **91** | 24 | 42 | 22 |
| φ² | i32 | 23 | **22** | 12 | 21 | 10 |
| φ² | i64 | 46 | **45** | 12 | 21 | 10 |
| silver | i32 | 25 | **24** | 15 | never (to wrap) | 12 |
| silver | i64 | 50 | **49** | 15 | never (to wrap) | 12 |
| plastic | i32 | 79 | **155** | 54 | 143 | 68 |
| plastic | i64 | 158 | **312** | 54 | 143 | 68 |

- **Agreement with the exact oracle: 139,361 decided candidates, 0 mismatches**
  (oracle = i128 dyadic evaluation of the same Q32 descriptor bits); 780 typed
  boundary refusals; 263,752 typed overflow stops. Bench common-candidate
  agreement adds 30,916 exact / 0 mismatch ([BENCH.md](BENCH.md)).
- **Wrap depths are one step below the AUDIT-M4 formula for the φ-family**
  because deflation from a unit lift reaches F_{g+1} (λ⁻ᵍ coefficients), one
  Fibonacci index ahead of inflation's F_g. E1's 46/92 is the inflate
  direction; the typed deflate stops are 45/91. Direction matters.
- **The formula is φ-normalised, not universal.** Plastic's λ⁻ᵍ coefficients
  grow as (√λ)^g (the reciprocal complex conjugates have modulus √λ), so the
  measured wrap is ~2× the formula: 155/312 vs 79/158. The regime table runs
  plastic to the measured wrap.
- **The [inferred] g≤22 decision bound (AUDIT-M4 §2.2) is confirmed in law.**
  Raw Q32-vs-true-geometry flips begin where descriptor error ~ N·λ^g·2⁻³³
  meets the natural gap ~ λ⁻ᵍ, i.e. λ^{2g} ~ 2³³/N. Measured onsets at the
  N=D companion embedding (perp dim 1): g=24 (φ), g=12 (φ²). Scaling to N=5
  (subtract ln(5/2)/(2 ln λ)) gives 22.3 / 11.2 — the audit's 22 / 11 within ±1.
- **The refusal band buys depth.** With the house margin 0.05, would-be flips
  become typed `BoundaryUncertain` (exact squared gap as data); guarded
  true-flip onsets move to g=42 (φ), 21 (φ²), 143 (plastic), and silver never
  flips while guarded. Motivation, measured in AUDIT-M4/E3: detection is 100%
  for internal s < 0.6, 18.0% for 0.6 ≤ s < 0.7, **0% for s ≥ 0.7** — the
  window test carries no information near ∂W, so the engine refuses instead
  of flipping a coin. Caveat measured here: a fixed margin is only valid while
  margin ≫ N·|a_g|·2⁻³³; at g=42 (φ) the 0.05 margin itself is breached.

## Crossover (bench, [BENCH.md](BENCH.md))

> **O(1) memory, Θ(g) time on fixed limbs (Θ(g²) to stay exact past g_max),
> refusal near boundary.** Pull wins memory from g=2 (98× φ, 250× plastic,
> growing to 8,450× / 71,874× at the box cap) and beats per-query naive
> inflate-and-filter time at every measured g; against a cached oracle
> amortized over Q=64 queries, pull's per-query time crosses at **g=2 (φ)**
> and **g=160 (plastic)** — depth is never free, and caching beats
> re-deflation. The reference's "g=10,000 costs the same as g=2" is refuted:
> measured ops/candidate = g·N·(2D−1), linear; the Θ(g²) limb-op law is the
> multi-limb continuation cost past g_max (analytic, audit-reproduced), which
> this engine declines by refusing typed at the wrap depth.

## What the reference got right (respectfully, specifically)

1. **The inverse companion is exact and division-free.** For λ^D = Σ c_k λ^k
   with c0 = ±1: x'_{D−1} = c0·x0, x'_k = x_{k+1} − c0·c_{k+1}·x0. Verified:
   deflate(inflate(x)) == x exactly, 100,000 seeded cases per limb width,
   D ∈ {2,3,4}, c0 both signs, both walk directions, 0 failures
   (`tests/props.rs`, fixed seed 0x1F5EED02).
2. **O(1) register memory is real.** One N×D stack array, no tree, no heap;
   the bench measures 32 B (φ) / 72 B (plastic) per live coordinate at every g.
3. **The 2-bit trit packing plugs in unchanged.** 16 trits/u32, codes
   00/01/10 = 0/+1/−1, 11 reserved — byte-identical to the published crate;
   3^6 = 729 deltas exhaustively round-trip (`tests/props.rs`).
4. **Lift → neighbors → deflate → window is a sound pipeline** on the common
   candidate set: 170,277 decided candidates across regime + bench, 0 silent
   mismatches against the exact oracle.

## What the reference got wrong (the house-law corrections)

1. **`wrapping_*` everywhere.** Silent wrap at the limb bound is exactly the
   E1 failure (step 47/93). Here every operation is checked; overflow is
   `Error::DepthOverflow { depth }` / `Verdict::DepthOverflow { depth }` —
   g_max is visible at runtime, not silent.
2. **"g=10,000 costs the same as g=2."** False: Θ(g) fixed-limb work measured,
   Θ(g²) multi-limb (AUDIT-M4 §3.1). The engine refuses at g_max instead.
3. **The silent boundary flip.** `perp_norm_sq > max_sq → false` with no
   uncertainty class ignores E3's 0% detection for s ≥ 0.7. Here: typed
   `BoundaryUncertain { gap_sq, norm_sq, radius_sq, inside }` whenever the
   shadow norm lies strictly inside (r−m, r+m).
4. **"Only 3^N neighbors can possibly cover x_query."** True for the lift
   rounding residual, false for the full window preimage: the exhaustive box
   finds accepted points outside ±1 (up to 1.16M box-only accepts at plastic
   g=160, R capped 16). Coverage is a lift claim, not a window claim.
5. **The g_max formula as universal.** φ-normalised (ln √5, growth λ^g);
   plastic grows coefficients as (√λ)^g and wraps at ~2× the formula.
6. **Q32 range is a regime too.** Before ring wrap, the squared-norm test
   leaves Q32 (|coord| ≥ 2^15.5) and the integer scale leaves i32
   (|a_g·n| ≥ 2^31); both are typed stops, both measured (onset column).

## Known limits (stated plainly)

- N ≤ 6 for full 3^N enumeration (house cap; 729 candidates, one trit word).
  The reference's N=12 sparse-shell/Gray-code route is [design], not here.
- D ≤ 8, MAX_DIM_N = 16 stack arrays (reference bounds kept).
- Fixed-width limbs only. Multi-limb exact continuation past g_max (the Θ(g²)
  regime) is [design]; the typed refusal is the honest v0.1 alternative.
- The margin is a declared constant; depth-adaptive margins
  (m(g) ∝ N·|a_g|·2⁻³³) are [design]. Measured breach points above.
- No CUDA/warp port here (reference §3 is [design] for this lane); the core is
  the integer-only reference oracle a GPU port would be checked against.
- Window geometry is a norm ball in E_perp with phason γ; polytope windows and
  γ-refinement (AUDIT-M4 S3) are out of scope.

## Overflow policy (house style)

Every arithmetic operation is checked. Overflow is a typed error carrying the
generation depth reached — never wrapping, never saturating, never panicking.
No floating-point type exists in the library (f64 appears only in test/example
descriptor construction and the true-geometry oracle). `#![no_std]`,
`#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`, zero dependencies.

## Testing

- `tests/props.rs` — fixed seed 0x1F5EED02 (splitmix64): 100,000 seeded
  round-trip cases per width (8 algebras × 12,500, D ∈ {2,3,4}, c0 = ±1),
  wrap-depth goldens (45/91 deflate, typed), 300,000 Q32 op checks vs an i128
  oracle, 50,000 lift-rounding checks, exhaustive 3^N trit enumeration.
- `tests/pull.rs` — goldens: exact accepted position, gap-0 refusal on the
  radius, nonzero exact gap inside the band, rejection outside the band,
  typed depth overflow at 45/91, lift overflow, bad-spec typing.
- `examples/regime.rs` — the regime grid (writes REGIME-TABLE.md).
- `examples/bench.rs` — the crossover bench (writes BENCH.md).

Gates: `cargo test`, `cargo test --release`, `cargo +1.70.0 test`,
`cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
See [RESULTS-P02.md](RESULTS-P02.md) for asked-vs-measured and gate outputs.
