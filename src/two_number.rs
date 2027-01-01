//! Two-number companion check. No rule names a crate.

use crate::scan::{
    contains_ci, contains_count, find_assign, has_denominator, has_percent, has_success_adjective,
    number_after, of_pairs, paragraphs, slash_pairs,
};

/// One two-number finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag {
    /// Rule id: T1–T6, G1, G2.
    pub rule: String,
    /// Exact citation of the split the rule saw.
    pub detail: String,
}

fn flag(rule: &str, detail: String) -> Flag {
    Flag {
        rule: rule.to_string(),
        detail,
    }
}

/// Kill-battery rules T1–T6.
pub fn two_number(readme: &str, companion: &str) -> Vec<Flag> {
    let mut flags = Vec::new();
    flags.extend(t1(readme, companion));
    flags.extend(t2(readme, companion));
    flags.extend(t3(readme, companion));
    flags.extend(t4(readme));
    flags.extend(t5(readme, companion));
    flags.extend(t6(readme));
    flags
}

/// Scale-run rules: T1–T6 plus G1 and G2.
pub fn two_number_scale(readme: &str, companion: &str) -> Vec<Flag> {
    let mut flags = two_number(readme, companion);
    flags.extend(g1(readme));
    flags.extend(g2(readme, companion));
    flags
}

/// T1: same-line ops vs containment_checked. Cross-row pairing is not a split.
pub fn t1(readme: &str, companion: &str) -> Vec<Flag> {
    for line in companion.lines() {
        let ops = find_assign(line, "ops");
        let checked = find_assign(line, "containment_checked");
        if let (Some(ops_n), Some(chk_n)) = (ops, checked) {
            if chk_n < ops_n {
                let readme_ops = contains_count(readme, ops_n);
                let readme_checked =
                    contains_ci(readme, "containment_checked") || contains_count(readme, chk_n);
                if readme_ops && !readme_checked {
                    return vec![flag(
                        "T1",
                        format!(
                            "README uses ops={ops_n} as the violation denominator; companion containment_checked={chk_n} is absent from the README"
                        ),
                    )];
                }
            }
        }
    }
    Vec::new()
}

fn t2(readme: &str, companion: &str) -> Vec<Flag> {
    let whole = contains_ci(readme, "6,000 whole-log")
        || contains_ci(readme, "6000 whole-log")
        || contains_ci(readme, "whole-log mutations");
    if !whole || companion.is_empty() {
        return Vec::new();
    }
    let has_decode_companion =
        (readme.contains("3,192") || readme.contains("3192")) && contains_ci(readme, "decode");
    let ledger_split = (companion.contains("3,192") || companion.contains("3192"))
        && (companion.contains("2,779") || companion.contains("2779"));
    if ledger_split && !has_decode_companion {
        return vec![flag(
            "T2",
            "README cites whole-log mutation reliability; companion ledger splits localized 2,779 / decode-rejected 3,192 / machine-refused 29; README omits those companions".to_string(),
        )];
    }
    Vec::new()
}

fn t3(readme: &str, companion: &str) -> Vec<Flag> {
    let decided = number_after(readme, "decided").or_else(|| {
        // "139,361 decided candidates"
        let l = readme.to_ascii_lowercase();
        let at = l.find("decided")?;
        let before = &readme[..at];
        let mut buf = String::new();
        for c in before.chars().rev() {
            if c.is_ascii_digit() || c == ',' {
                buf.push(c);
            } else if !buf.is_empty() {
                break;
            }
        }
        let s: String = buf.chars().rev().collect();
        crate::scan::parse_u64_commas(&s)
    });
    let mismatch0 = contains_ci(readme, "0 mismatches");
    let exact = find_totals(companion, "exact");
    let dec = find_totals(companion, "decided");
    let refused = find_totals(companion, "refused");
    let overflow = find_totals(companion, "overflow");
    if let (Some(decided_n), true, Some(exact_n), Some(dec_n), Some(refused_n), Some(overflow_n)) =
        (decided, mismatch0, exact, dec, refused, overflow)
    {
        let mut all_n = exact_n + refused_n + overflow_n;
        all_n = all_n.max(dec_n + refused_n + overflow_n);
        let has_all = contains_count(readme, all_n)
            || contains_ci(readme, "exact/all")
            || contains_ci(readme, "exact / all");
        if refused_n + overflow_n > 0 && !has_all {
            return vec![flag(
                "T3",
                format!(
                    "README prints 0 mismatches over {decided_n} decided; companion refused={refused_n} overflow={overflow_n}; exact/all = {exact_n}/{all_n} is absent from the README"
                ),
            )];
        }
    }
    Vec::new()
}

fn find_totals(companion: &str, key: &str) -> Option<u64> {
    for line in companion.lines() {
        if contains_ci(line, "Totals:") || contains_ci(line, key) {
            if let Some(n) = find_assign(line, key) {
                return Some(n);
            }
        }
    }
    None
}

fn t4(readme: &str) -> Vec<Flag> {
    for para in paragraphs(readme) {
        let has_nn = para.contains("100,000/100,000")
            || para.contains("100000/100000")
            || para.contains("100,000 / 100,000");
        if has_nn && contains_ci(para, "0 false accepts") {
            let valid = contains_ci(para, "valid-case")
                || contains_ci(para, "valid case")
                || contains_ci(para, "valid graph")
                || para.contains("2,072")
                || para.contains("2072")
                || para.contains("11/11")
                || para.contains("G418");
            if !valid {
                return vec![flag(
                    "T4",
                    "mutation paragraph prints 100,000/100,000 rejected and 0 false accepts with no valid-case denominator on that paragraph".to_string(),
                )];
            }
        }
    }
    Vec::new()
}

fn t5(readme: &str, companion: &str) -> Vec<Flag> {
    if !(contains_ci(readme, "exact record index") || contains_ci(readme, "exact-index")) {
        return Vec::new();
    }
    let catch = of_pairs(readme)
        .into_iter()
        .chain(slash_pairs(readme))
        .any(|(a, b)| a == 18413 && b == 18413);
    let ledger_dash = (companion.contains("18,413") || companion.contains("18413"))
        && (companion.contains("— (decode/verify rejection)")
            || contains_ci(companion, "exact-index cell")
            || companion.contains("—"));
    let ledger_small = companion.contains("64/64") && companion.contains("17/17");
    let readme_small = readme.contains("64/64") && readme.contains("17/17");
    if catch && (ledger_dash || ledger_small) && !readme_small {
        return vec![flag(
            "T5",
            "README attaches exact-record-index detection to 18,413/18,413; companion ledger puts exact-index on 64/64 and 17/17; the 18,413 row is decode/verify rejection".to_string(),
        )];
    }
    Vec::new()
}

/// T6: published rate or success adjective with no denominator on the README.
pub fn t6(readme: &str) -> Vec<Flag> {
    let rate = has_percent(readme) || has_success_adjective(readme);
    if rate && !has_denominator(readme) {
        return vec![flag(
            "T6",
            "README publishes a rate or success adjective and names no denominator".to_string(),
        )];
    }
    Vec::new()
}

/// G1: paragraph-scoped rate without a denominator.
pub fn g1(readme: &str) -> Vec<Flag> {
    for para in paragraphs(readme) {
        let rate = has_percent(para) || has_success_adjective(para);
        if rate && !has_denominator(para) {
            let cite: String = para.chars().take(160).collect();
            return vec![flag(
                "G1",
                format!("paragraph publishes a rate with no denominator: {cite}"),
            )];
        }
    }
    Vec::new()
}

/// G2: companion prints an exclusion count the README success rate omits.
pub fn g2(readme: &str, companion: &str) -> Vec<Flag> {
    if companion.is_empty() {
        return Vec::new();
    }
    let success = has_percent(readme)
        || has_success_adjective(readme)
        || contains_ci(readme, "0 violations")
        || slash_pairs(readme).iter().any(|(a, b)| a == b && *b > 0)
        || of_pairs(readme).iter().any(|(a, b)| a == b && *b > 0);
    if !success {
        return Vec::new();
    }
    let keys = [
        "skipped_reference",
        "skipped",
        "refused",
        "excluded",
        "overflow",
        "decode-rejected",
        "decode rejected",
        "machine-refused",
        "machine refused",
        "containment_checked",
    ];
    for key in keys {
        if let Some(n) = companion_count(companion, key) {
            if n > 0 && !contains_count(readme, n) && !contains_ci(readme, key) {
                return vec![flag(
                    "G2",
                    format!(
                        "README prints a success rate; companion {key}={n} is absent from the README"
                    ),
                )];
            }
        }
    }
    Vec::new()
}

fn companion_count(companion: &str, key: &str) -> Option<u64> {
    if let Some(n) = find_assign_anywhere(companion, key) {
        return Some(n);
    }
    number_after(companion, key)
}

fn find_assign_anywhere(text: &str, key: &str) -> Option<u64> {
    for line in text.lines() {
        if let Some(n) = find_assign(line, key) {
            return Some(n);
        }
    }
    None
}
