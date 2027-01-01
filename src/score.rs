//! Score a published claim surface. Unknown fails closed.

use crate::cvl::compile_cvl;
use crate::two_number::{two_number, two_number_scale, Flag};
use constraint_vacuity_lint::{lint, parse_set, render_report, Disease, LintVerdict, Report};
use std::fs;
use std::path::Path;

/// Three-valued honesty verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Lint Clean and no two-number flag, and the README was read.
    Clean,
    /// A T-rule fired or the lint reported Vacuous.
    Flagged,
    /// README unreadable, lint unparseable, or lint Undecidable.
    Unknown,
}

impl Verdict {
    /// Stable wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Clean => "Clean",
            Verdict::Flagged => "Flagged",
            Verdict::Unknown => "Unknown",
        }
    }
}

/// One scored claim surface.
#[derive(Clone, Debug)]
pub struct Score {
    /// Verdict. Unknown is never Clean.
    pub verdict: Verdict,
    /// Lint verdict name.
    pub lint_verdict: String,
    /// Lint disease codes.
    pub lint_diseases: Vec<String>,
    /// Two-number flags.
    pub flags: Vec<Flag>,
    /// Why Unknown, if Unknown.
    pub reason: Option<String>,
}

/// Score README + companion text. `scale` adds G1/G2.
pub fn score_texts(readme: &str, companion: &str, scale: bool) -> Score {
    let set = compile_cvl(readme);
    let report = lint(&set);
    let flags = if scale {
        two_number_scale(readme, companion)
    } else {
        two_number(readme, companion)
    };
    finish(report, flags)
}

/// Score files. Missing README → Unknown.
pub fn score_paths(readme: &Path, companion: Option<&Path>, scale: bool) -> Score {
    let text = match fs::read_to_string(readme) {
        Ok(t) => t,
        Err(_) => {
            return Score {
                verdict: Verdict::Unknown,
                lint_verdict: "unparseable".to_string(),
                lint_diseases: Vec::new(),
                flags: Vec::new(),
                reason: Some("README unreadable".to_string()),
            };
        }
    };
    let companion_text = companion
        .and_then(|p| fs::read_to_string(p).ok())
        .unwrap_or_default();
    score_texts(&text, &companion_text, scale)
}

fn finish(report: Report, flags: Vec<Flag>) -> Score {
    let diseases: Vec<String> = report
        .findings
        .iter()
        .map(|f| f.disease.code().to_string())
        .collect();
    let lint_verdict = match report.verdict() {
        LintVerdict::Clean => "Clean".to_string(),
        LintVerdict::Vacuous => "Vacuous".to_string(),
        LintVerdict::Undecidable => "Undecidable".to_string(),
    };
    let verdict = match report.verdict() {
        LintVerdict::Undecidable => Verdict::Unknown,
        LintVerdict::Vacuous => Verdict::Flagged,
        LintVerdict::Clean => {
            if flags.is_empty() {
                Verdict::Clean
            } else {
                Verdict::Flagged
            }
        }
    };
    Score {
        verdict,
        lint_verdict,
        lint_diseases: diseases,
        flags,
        reason: None,
    }
}

/// Lint a CVL1 JSON file. Exit-style: Clean / Vacuous / Undecidable.
pub fn lint_cvl_text(text: &str) -> Result<(LintVerdict, Report, String), String> {
    let set = parse_set(text).map_err(|e| e.to_string())?;
    let report = lint(&set);
    let rendered = render_report(&set, &report);
    Ok((report.verdict(), report, rendered))
}

/// True when the D1 fixture names D1.
pub fn d1_named(report: &Report) -> bool {
    report
        .findings
        .iter()
        .any(|f| f.disease == Disease::NoConstructibleFailureMode)
}
