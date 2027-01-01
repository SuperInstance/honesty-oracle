//! Score a published README, lint a CVL1 file, or run the lint self-test.

#![forbid(unsafe_code)]

use honesty_oracle::{d1_named, lint_cvl_text, score_paths, Verdict};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

fn usage() -> ! {
    eprintln!(
        "usage:\n  honesty-oracle score --readme PATH [--results PATH] [--regime PATH] [--scale]\n  honesty-oracle lint-cvl PATH\n  honesty-oracle self-test --clean PATH --d1 PATH"
    );
    process::exit(2);
}

fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let cmd = args.remove(0);
    match cmd.as_str() {
        "score" => cmd_score(&args),
        "lint-cvl" => cmd_lint(&args),
        "self-test" => cmd_self_test(&args),
        _ => usage(),
    }
}

fn flag_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}

fn cmd_score(args: &[String]) {
    let readme = match flag_value(args, "--readme") {
        Some(p) => PathBuf::from(p),
        None => usage(),
    };
    let companion = flag_value(args, "--results")
        .or_else(|| flag_value(args, "--regime"))
        .map(PathBuf::from);
    let scale = args.iter().any(|a| a == "--scale");
    let score = score_paths(&readme, companion.as_deref(), scale);
    println!("verdict: {}", score.verdict.as_str());
    println!("lint: {}", score.lint_verdict);
    if !score.lint_diseases.is_empty() {
        println!("diseases: {}", score.lint_diseases.join(","));
    }
    for f in &score.flags {
        println!("{}: {}", f.rule, f.detail);
    }
    if let Some(reason) = &score.reason {
        println!("reason: {reason}");
    }
    match score.verdict {
        Verdict::Clean => process::exit(0),
        Verdict::Flagged => process::exit(1),
        Verdict::Unknown => process::exit(2),
    }
}

fn cmd_lint(args: &[String]) {
    let path = match args.first() {
        Some(p) => p,
        None => usage(),
    };
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("unreadable: {e}");
            process::exit(2);
        }
    };
    match lint_cvl_text(&text) {
        Ok((verdict, _, rendered)) => {
            print!("{rendered}");
            match verdict {
                constraint_vacuity_lint::LintVerdict::Clean => process::exit(0),
                constraint_vacuity_lint::LintVerdict::Vacuous => process::exit(1),
                constraint_vacuity_lint::LintVerdict::Undecidable => process::exit(2),
            }
        }
        Err(e) => {
            eprintln!("parse: {e}");
            process::exit(2);
        }
    }
}

fn cmd_self_test(args: &[String]) {
    let clean = match flag_value(args, "--clean") {
        Some(p) => p,
        None => usage(),
    };
    let d1 = match flag_value(args, "--d1") {
        Some(p) => p,
        None => usage(),
    };
    let clean_text = fs::read_to_string(&clean).unwrap_or_else(|e| {
        eprintln!("unreadable clean: {e}");
        process::exit(2);
    });
    let d1_text = fs::read_to_string(&d1).unwrap_or_else(|e| {
        eprintln!("unreadable d1: {e}");
        process::exit(2);
    });
    let (cv, _, _) = lint_cvl_text(&clean_text).unwrap_or_else(|e| {
        eprintln!("parse clean: {e}");
        process::exit(2);
    });
    let (_dv, dreport, _) = lint_cvl_text(&d1_text).unwrap_or_else(|e| {
        eprintln!("parse d1: {e}");
        process::exit(2);
    });
    let clean_ok = cv == constraint_vacuity_lint::LintVerdict::Clean;
    let d1_ok = d1_named(&dreport);
    println!(
        "self-test clean={} d1={} pass={}",
        clean_ok,
        d1_ok,
        clean_ok && d1_ok
    );
    if clean_ok && d1_ok {
        process::exit(0);
    }
    process::exit(1);
}
