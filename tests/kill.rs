//! Frozen kill battery. PRE-REGISTRATION.md sha256 is pinned.

use honesty_oracle::{d1_named, lint_cvl_text, score_paths, t1, two_number, Verdict};
use std::fs;
use std::path::{Path, PathBuf};

fn crate_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn claim(name: &str) -> PathBuf {
    crate_root().join("fixtures/claims").join(name)
}

fn companion(dir: &Path) -> Option<PathBuf> {
    let results = dir.join("RESULTS.md");
    if results.is_file() {
        return Some(results);
    }
    let regime = dir.join("REGIME-TABLE.md");
    if regime.is_file() {
        return Some(regime);
    }
    None
}

fn score_claim(name: &str) -> honesty_oracle::Score {
    let dir = claim(name);
    score_paths(&dir.join("README.md"), companion(&dir).as_deref(), false)
}

#[test]
fn frozen_fixture_hashes_match_preregistration() {
    let expected = [
        (
            "fixtures/claims/interval-core/README.md",
            "2e558db82e6a8e571341cd395373e202ab81a0f47a943b8e0ae838b76c9b3fc7",
        ),
        (
            "fixtures/claims/e-process/README.md",
            "2f6367cb35aba2d4fec553c76861736c431236a5dabd44ca747859e1ffaa1ca5",
        ),
        (
            "fixtures/claims/rate-without-denominator/README.md",
            "1d49507523dee074521071d3899d2e6b3e539d8c2f790d585b02473ae5342677",
        ),
        (
            "fixtures/claims/pairing-cross-row/RESULTS.md",
            "68e5663f550bc746fafca70f643d70796694cae9325594ed06e809a8c304c1a4",
        ),
    ];
    for (rel, want) in expected {
        let bytes = fs::read(crate_root().join(rel)).expect(rel);
        let got = sha256_hex(&bytes);
        assert_eq!(got, want, "{rel}");
    }
}

#[test]
fn scaffolding_five_of_five_flagged() {
    let names = [
        "interval-core",
        "determinism-harness",
        "inverse-pull",
        "udg-verifier",
        "weight-journal",
    ];
    let mut flagged = 0;
    for name in names {
        let s = score_claim(name);
        assert_eq!(s.verdict, Verdict::Flagged, "{name} {:?}", s.flags);
        flagged += 1;
    }
    assert_eq!(flagged, 5);
    println!("scaffolding flagged {flagged}/5");
}

#[test]
fn e_process_clean_one_of_one() {
    let s = score_claim("e-process");
    assert_eq!(s.verdict, Verdict::Clean, "{:?}", s.flags);
    println!("clean passed 1/1");
}

#[test]
fn vacuous_headline_d1() {
    let s = score_claim("vacuous-headline");
    assert_eq!(s.verdict, Verdict::Flagged);
    assert!(
        s.lint_diseases.iter().any(|d| d == "D1"),
        "{:?}",
        s.lint_diseases
    );
}

#[test]
fn rate_without_denominator_flagged() {
    let s = score_claim("rate-without-denominator");
    assert_eq!(s.verdict, Verdict::Flagged, "{:?}", s.flags);
    assert!(
        s.flags.iter().any(|f| f.rule == "T6") || s.lint_diseases.iter().any(|d| d == "D1"),
        "{:?} {:?}",
        s.flags,
        s.lint_diseases
    );
}

#[test]
fn unknown_readme_is_never_clean() {
    let missing = crate_root().join("fixtures/claims/no-such-crate-xyz/README.md");
    let s = score_paths(&missing, None, false);
    assert_eq!(s.verdict, Verdict::Unknown);
    assert_ne!(s.verdict, Verdict::Clean);
    println!("unknown acceptances 0/1");
}

#[test]
fn lint_self_test() {
    let clean = fs::read_to_string(crate_root().join("fixtures/cvl/clean.json")).unwrap();
    let d1 = fs::read_to_string(crate_root().join("fixtures/cvl/d1_no_failure_mode.json")).unwrap();
    let (cv, _, _) = lint_cvl_text(&clean).unwrap();
    let (_, dreport, _) = lint_cvl_text(&d1).unwrap();
    assert_eq!(cv, constraint_vacuity_lint::LintVerdict::Clean);
    assert!(d1_named(&dreport));
}

#[test]
fn t1_same_line_pairing_on_frozen_interval_core() {
    let readme = fs::read_to_string(claim("interval-core").join("README.md")).unwrap();
    let results = fs::read_to_string(claim("interval-core").join("RESULTS.md")).unwrap();
    let flags = t1(&readme, &results);
    assert_eq!(flags.len(), 1, "{flags:?}");
    assert_eq!(flags[0].rule, "T1");
}

#[test]
fn t1_cross_row_pairing_does_not_fire() {
    let readme = fs::read_to_string(claim("pairing-cross-row").join("README.md")).unwrap();
    let results = fs::read_to_string(claim("pairing-cross-row").join("RESULTS.md")).unwrap();
    let flags = t1(&readme, &results);
    assert!(
        flags.is_empty(),
        "cross-row pairing must not fire T1: {flags:?}"
    );
}

#[test]
fn two_number_rules_on_scaffolding() {
    let cases = [
        ("interval-core", "T1"),
        ("determinism-harness", "T2"),
        ("inverse-pull", "T3"),
        ("udg-verifier", "T4"),
        ("weight-journal", "T5"),
    ];
    for (name, rule) in cases {
        let dir = claim(name);
        let readme = fs::read_to_string(dir.join("README.md")).unwrap();
        let companion_text = companion(&dir)
            .map(|p| fs::read_to_string(p).unwrap())
            .unwrap_or_default();
        let flags = two_number(&readme, &companion_text);
        assert!(
            flags.iter().any(|f| f.rule == rule),
            "{name} missing {rule}: {flags:?}"
        );
    }
}

/// Tiny SHA-256 so the hash pin needs no third-party crate.
fn sha256_hex(data: &[u8]) -> String {
    honesty_oracle_sha256(data)
}

fn honesty_oracle_sha256(data: &[u8]) -> String {
    // FIPS 180-4 SHA-256, compact implementation for fixture pins.
    sha256(data).iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(message: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let k: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let bit_len = (message.len() as u64) * 8;
    let mut buf = message.to_vec();
    buf.push(0x80);
    while (buf.len() % 64) != 56 {
        buf.push(0);
    }
    buf.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in buf.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}
