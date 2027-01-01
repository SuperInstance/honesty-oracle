# determinism-harness

**Claim (falsifiable):** replaying the same event log twice through the same
machine produces bit-identical state fingerprints, and a single-byte corruption
anywhere in that log is caught and blamed on the exact step that owns it —
measured: 0 drifts over 3 x 20,000 fixed-seed random logs (161,000 events
each, three replays per log), and 30,000 of 30,000 single-byte payload
mutations localized at the injected step (100.000%; threshold 99.9%), with 0
mis-localized and 0 undetected faults across 6,000 whole-log mutations.
Threshold: the drift count must be 0 and the mutation localization rate must be
at least 99.9%; the test suite fails otherwise.

*Prove your replay is a replay.*

An event-driven system is only reproducible if you can replay it. This crate
gives you the three pieces that make that claim checkable, and nothing else:

- a **canonical event log** — typed events (`seq`, `actor`, `kind`, `payload`)
  with exactly one valid byte encoding per event sequence, and a SHA-256 *log
  digest* that names the exact bytes you replayed;
- a **replay harness** — you supply a deterministic machine (the `Step`
  trait); the harness feeds it the log and records a fingerprint of the
  machine's state after every step;
- a **first-divergence comparison** — point it at two traces and it tells you
  the step at which they parted, not merely that they differ.

- Zero external dependencies. `#![forbid(unsafe_code)]`.
- The core is `no_std` and needs only `alloc`; the default `std` feature
  adds only `std::error::Error` implementations.
- SHA-256 implemented from FIPS 180-4 (public standard); unit-pinned vectors.
- MSRV: 1.70 (verified; see `RESULTS.md`).

## Quick start

```rust
use determinism_harness::{replay_compare, Event, EventLog, Harness, Step, StepError};

/// A counter: kind 0 adds the payload's bytes to the state.
struct Counter;

impl Step for Counter {
    type State = u64;

    fn init(&self, seed: u64) -> u64 {
        seed
    }

    fn step(&self, state: &mut u64, event: &Event) -> Result<(), StepError> {
        if event.kind != 0 || event.payload.len() != 8 {
            return Err(StepError::new(event.seq, event.kind, "not an add"));
        }
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&event.payload);
        *state = state.wrapping_add(u64::from_be_bytes(bytes));
        Ok(())
    }

    fn fingerprint(state: &u64) -> [u8; 32] {
        determinism_harness::sha256::sha256(&state.to_be_bytes())
    }
}

let mut log = EventLog::new();
log.push(Event::new(0, 1, 0, vec![0, 0, 0, 0, 0, 0, 0, 7])).unwrap();

let harness = Harness::new(Counter);
let first = harness.run(42, &log).unwrap();
let second = harness.run(42, &log).unwrap();

assert!(replay_compare(&first, &second).is_ok());
assert_eq!(first.final_fp, second.final_fp);
```

When two replays disagree, the harness says where:

```rust,ignore
let drift = replay_compare(&first, &other).unwrap_err();
assert_eq!(drift.step_index, 5);       // the first step that disagreed
assert_eq!(drift.cause, DriftCause::State);
```

## What is in the box

| Module | What it does |
|---|---|
| `event` | `Event` (`seq`, `actor`, `kind`, `payload`) and `EventLog`: canonical bytes (magic `WDTH`, version 1, big-endian, one valid byte string per log) plus the always-available SHA-256 log digest |
| `harness` | `Step` (your machine), `Harness::run(seed, log) -> TraceDigests` (one fingerprint per step plus the final one), and `replay_compare(run1, run2)` returning the first `Drift` |
| `chain` (feature `chain`, on by default) | An optional hash-chain wrapper over a log: `ChainedLog::verify_chain()` reports the exact index of the first broken link |
| `sha256` | Streaming SHA-256 from FIPS 180-4; no heap |
| `mutation` (feature `test-util`) | Single-byte fault injectors, for asking "where does the harness notice?" |

### Feature layout

| Feature | Default | What it adds |
|---|---|---|
| `std` | on | `std::error::Error` implementations |
| `chain` | on | the hash-chain wrapper |
| `test-util` | off | single-byte fault injectors |

The log digest is always available with no feature flag: the chain is a
wrapper, not a requirement.

## What it is for

- **Agent runtimes.** An agent loop is an event log: model output, tool call,
  tool result, approval. Replay the log and you can show the loop was
  deterministic, and a corrupted transcript is blamed on the step that owns
  the corrupted byte.
- **Weight-edit journals.** Every write to a model is an event. Replay the
  journal against a fresh engine and compare the final state; the harness
  tells you which write made the two runs part ways.
- **Game loops.** Input events, simulation ticks, network packets: a
  deterministic simulation should reach the same state from the same log. When
  it does not, the first-divergence report is the bug report.

It is also the smallest piece that other tools can sit on: a canonical log
format with a digest, and a comparison that reports a *step index* rather than
a boolean.

## Evidence labels

| Label | Meaning |
|---|---|
| [measured] | Numbers produced by this crate's own test suite in this workspace; see `RESULTS.md` |
| [proved: path] | Read directly in a cited file of this workspace |
| [unverified] | Not checkable here |

## Limitations

- The harness proves *equivalence of two replays of one log*. It does not
  prove your machine is deterministic in the first place: that is what the
  first replay against a second run shows, and only for the machine you wrote.
- Fingerprints are 32-byte digests of a state serialization you provide.
  A machine whose fingerprint collides will hide a divergence.
- The canonical encoding is one byte string per event sequence, not per event
  *set*: the order of the events is part of the log, and two logs with the
  same events in a different order have different digests.
- Sequence numbers must strictly increase, so a log cannot carry two events
  with the same `seq`. Duplicate *content* (the same event delivered twice)
  is fine and is pinned as a golden fixture.
- The optional hash chain detects tampering; it does not authenticate the
  author. Wrap the log digest externally if you need attestation.
- This crate makes a replay claim *checkable*: it proves two runs of the same
  log agree and localizes the first divergence. It does not prove that an
  arbitrary program is deterministic — that remains a property of your machine.

## Layout

- `RESULTS.md` — measured counts, evidence, honest limits
- `CHANGELOG.md`
- `LICENSE-MIT`, `LICENSE-APACHE`
