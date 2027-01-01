//! # honesty-oracle
//!
//! A published rate that hides its denominator is not a certificate.
//!
//! This crate reads a crate's README and optional RESULTS / REGIME-TABLE,
//! compiles the published claims into CVL1, runs `constraint-vacuity-lint`
//! 0.1.0, and checks the two-number law: numerator and denominator are
//! events of the claimed object, and refused, skipped, or excluded trials
//! are printed beside the metric. Both numbers, or neither.
//!
//! Verdicts are Clean, Flagged, or Unknown. Unknown fails closed.
//!
//! ```
//! use honesty_oracle::{score_texts, Verdict};
//!
//! let readme = "Certified exactness. The verifier decides with no tolerances.";
//! let score = score_texts(readme, "", false);
//! assert_eq!(score.verdict, Verdict::Flagged);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cvl;
pub mod scan;
pub mod score;
pub mod two_number;

/// The version of this crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use cvl::compile_cvl;
pub use score::{d1_named, lint_cvl_text, score_paths, score_texts, Score, Verdict};
pub use two_number::{t1, t6, two_number, two_number_scale, Flag};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
