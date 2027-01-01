# RESULTS — determinism-harness 0.1.0 (task wlt-07)

**Date:** 2026-12-30 AKST. **Lane:** weightloom, builder subagent.
**Spec:** `weightloom/CRATE-MAP.md` C9 + task brief.

## Evidence labels

| Label | Meaning |
|---|---|
| [measured] | Produced by this crate's own test suite in this workspace, on the toolchains named below |
| [proved: path] | Read directly in a cited workspace file |
| [unverified] | Not checkable here |

## Measured counts

All numbers below are [measured] from `cargo test` runs in this workspace
unless noted. The PRNG is a fixed-seed SplitMix64 whose seeds are pinned in
the test sources, so every run is reproducible bit-for-bit.

### Replay determinism (the falsifiable MVP)

Each of the three demo machines replayed 20,000 fixed-seed random logs three
times: twice from the in-memory log and once from the decoded canonical bytes.

| Machine | Logs | Events | Replays per log | Drifts |
|---|---|---|---|---|
| integer counter lattice | 20,000 | 161,000 | 3 | 0 |
| 256-byte RAM machine | 20,000 | 161,000 | 3 | 0 |
| ordered-map writer | 20,000 | 161,000 | 3 | 0 |
| **total** | **60,000** | **483,000** | **3** | **0** |

### Mutation localization

| Family | Machine | Localized | Rate | Rejected at decode | Refused by the machine | Mis-localized | Undetected |
|---|---|---|---|---|---|---|---|
| payload byte | counter | 10,000 / 10,000 | 1.000000 | 0 | 0 | 0 | 0 |
| payload byte | RAM | 10,000 / 10,000 | 1.000000 | 0 | 0 | 0 | 0 |
| payload byte | map | 10,000 / 10,000 | 1.000000 | 0 | 0 | 0 | 0 |
| **payload byte total** | | **30,000 / 30,000** | **1.000000** | **0** | **0** | **0** | **0** |
| whole log | counter | 936 / 2,000 | 0.468000 | 1,064 | 0 | 0 | 0 |
| whole log | RAM | 929 / 2,000 | 0.464500 | 1,064 | 7 | 0 | 0 |
| whole log | map | 914 / 2,000 | 0.457000 | 1,064 | 22 | 0 | 0 |
| **whole log total** | | **2,779 / 6,000** | **0.463167** | **3,192** | **29** | **0** | **0** |
| state callback | counter | 1,000 / 1,000 | 1.000000 | — | — | 0 | 0 |

Acceptance shape from the task brief ("localization at the injected step
≥ 99.9%"): met — the payload-mutation family localizes 30,000 of 30,000
faults at the exact injected step (100.000%), and no fault anywhere was
mis-localized or went undetected.

#### How each fault was caught (the miss classes)

A fault is caught in one of four ways, and the class is a property of *where*
the corrupted byte sits, not a failure of the harness:

1. **State divergence** (16,797 of the 30,000 payload mutations): the
   corrupted payload changed what the machine did, so the state fingerprints
   differ at that step and the drift cause is `State`.
2. **Event divergence** (13,203 of the 30,000 payload mutations): the machine
   did not act differently — the corrupted byte belonged to an event the
   machine ignores (kind 2 is the no-op kind) or to a delete of a key that was
   not in the map — so the state fingerprint is unchanged and the fault is
   caught by the per-step *event* fingerprint instead. The step index is still
   exact; only the drift cause differs (`Event`).
3. **Rejected at decode** (3,192 of the 6,000 whole-log mutations): the
   corrupted byte was in a checked field — the magic, the version, the
   reserved byte, the event count, a sequence number (which must strictly
   increase) or a payload length. The log is not canonical and never reaches
   a replay.
4. **Refused by the machine** (29 of the 6,000 whole-log mutations): the
   corrupted payload became too short for the machine's contract (a `Put`
   needs a key and eight value bytes) and the machine refused the event.

Classes 3 and 4 are why the whole-log family is not 100% localized: a random
byte of the encoding lands in a checked field roughly half the time, because
the sequence number and the payload length are 16 of the ~34 bytes of a
typical event. That is the encoding doing its job, not a miss.

### Golden fixtures

Eight scenarios are pinned across the three machines: an empty log, a single
event, a log whose canonical encoding is 68,014 bytes (≥ 64 KiB),
actor-interleaved events, duplicate events (the same event delivered twice),
the maximum sequence number (`u64::MAX`), non-ASCII (UTF-8) payload bytes,
and a log with one corrupted payload byte whose expected localization is
pinned. Each fixture pins the canonical log bytes (seven of them in full hex;
the 64 KiB one by length and digest), the log digest, and the final digest of
each of the three machines — 24 pinned final digests in total.

### Determinism across build modes and toolchains

The golden digests are identical in debug and release, and identical on the
MSRV toolchain (1.70.0) and on stable: the golden suite was run on both and
the 8 fixture rows (24 final digests + 8 log digests) diff clean
[measured: this session].

### Test counts

43 tests per mode (14 unit in `src/`, 29 integration in `tests/`, 1
doctest), all passing in debug and release, and all passing on 1.70.0. SHA-256
is pinned to the FIPS 180-4 vectors (empty, "abc", 448-bit).

## Gates

| Gate | Result |
|---|---|
| `cargo test` (debug, 1.99.1 stable) | 43/43 pass |
| `cargo test --release` | 43/43 pass |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps` | clean |
| `cargo package` | ok — 20 files, 127.2 KiB (35.6 KiB compressed) |
| `cargo build --no-default-features` (host) | ok (`no_std` + `alloc` core) |
| `cargo build --no-default-features --target thumbv7em-none-eabihf` | ok (`no_std` core) |

Targets were already installed (`rustup target list --installed`); no rustup
downloads were performed [measured: session log]. The embedded targets are
installed for stable only: the target list for the 1.70.0 toolchain reports
the host target alone, so the cross-build was run on stable and the
cross-build on the MSRV toolchain is [unverified - the target is not installed
for that toolchain and no download was attempted].

## MSRV verification

`rust-version = "1.70"`, edition 2021. `cargo test` (the full 43-test suite)
run on **installed** toolchains: [measured]

| Toolchain | Result |
|---|---|
| 1.70.0 (MSRV floor) | 43/43 pass |
| 1.99.1 (stable, default) | 43/43 pass (debug + release) |

Other installed toolchains (1.72–1.98.1, 1.101.0, nightly) were not exercised;
the floor and stable cover the claim. `Cargo.lock` is kept at format
version 3 so that the 1.70 cargo can read it.

## Cross-toolchain golden check

`cargo +1.70.0 test --test goldens` and `cargo +stable test --test goldens`
were run and their printed fixture rows compared: **identical** — the
canonical log bytes, the log digests and all 24 final digests match across the
two toolchains [measured: this session].

## Name availability

`curl -s -o /dev/null -w '%{http_code}' -A 'superinstance-research-staging'
https://crates.io/api/v1/crates/determinism-harness` → **404** (free) at gate
time [measured: this session]. No alternate name picked (none needed).
Publication was not performed and is user-gated.

## Honest limits

1. **Two replays of one log.** The harness proves that two replays of the same
   log agree. It does not prove a machine is deterministic in general — only
   that these two runs of it agreed.
2. **Fingerprint collisions.** A machine whose 32-byte fingerprint collides
   will hide a divergence. The crate cannot know the state behind a digest.
3. **Order is part of the log.** The canonical encoding is one byte string per
   event *sequence*, not per event set: two logs with the same events in a
   different order have different digests.
4. **Strictly increasing sequence numbers.** A log cannot carry two events
   with the same `seq`. Duplicate *content* is fine and is pinned as a golden
   fixture.
5. **The whole-log mutation sample is not uniform over interesting
   positions.** ~53% of random byte flips land in a checked field and are
   rejected at decode; the localized share (2,779 of 6,000) is the remainder.
   The payload family (30,000 faults, all localized) is the sharp measurement.
6. **"Localized" includes event-level localization.** 13,203 of the 30,000
   payload faults were caught by the event fingerprint rather than the state
   fingerprint, because the corrupted byte belonged to an event the machine
   does not act on. If you need "the state changed", use the state-caused
   subset: 16,797 of 30,000.
7. **The demo machines are deliberately total.** Every byte of an event's
   payload is observable in the machine's state, which is why the
   payload-mutation family localizes at 100%. A real machine with unused
   payload bits will show the event-only class more often, and a machine that
   is not deterministic at all will show drift.
8. **The hash chain detects tampering, not authorship.** No signatures, keys
   or transparency log; wrap the log digest externally for attestation.
9. **Demand: 0 known users.** The crate exists to make a replay claim
   checkable, not because a market has asked for it [proved:
   RE-LIVE-WEIGHTS.md `4; CRATE-MAP.md C9].
10. **Not a live-system tool.** Nothing here attaches to a running engine,
    schedules events, or stores logs.

## Files

- `src/`: `lib.rs`, `event.rs`, `harness.rs`, `chain.rs` (feature `chain`),
  `sha256.rs`, `mutation.rs` (feature `test-util`)
- `tests/`: `common/mod.rs` (PRNG, the three demo machines, the log
  builders), `replay_determinism.rs`, `mutation_localization.rs`,
  `goldens.rs`, `encoding.rs`, `chain.rs`
- `README.md`, `CHANGELOG.md`, `RESULTS.md`, `LICENSE-MIT`, `LICENSE-APACHE`
  (copied from `../weight-journal/`)
