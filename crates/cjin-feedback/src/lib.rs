//! Inefficient-test feedback (spec section 11).

use cjin_cases::{TestCase, TestKind};
use cjin_report::Feedback;
use cjin_rows::{Row, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// A micro-lib's size: more source files or tests than this in one crate makes its tests broad.
const MICRO_LIB_FILES: usize = 20;
const MICRO_LIB_TESTS: usize = 50;

/// One test the feedback looks at: its id, its registration rows, how long it took, and why it was picked.
pub struct Looked<'a> {
    pub id: &'a str,
    /// The cargo package folder the test belongs to: broad-crate feedback names only that package (ruling 68).
    pub package: Option<&'a str>,
    pub rows: &'a [Row],
    pub duration_ms: i64,
    pub why: &'a [String],
    pub pytest: bool,
}

pub fn feedback(
    looked: &[Looked],
    verb: &str,
    tests_per_package: &BTreeMap<String, usize>,
    packages: &std::collections::BTreeSet<String>,
    recommend: bool,
) -> Vec<Feedback> {
    let mut out = Vec::new();
    let mut broad: BTreeMap<String, (usize, Vec<&Looked>)> = BTreeMap::new();
    for l in looked {
        for (package, files) in rust_files_by_package(l.rows, packages).into_iter().filter(|(p, _)| Some(p.as_str()) == l.package) {
            let many_tests = tests_per_package.get(&package).copied().unwrap_or(0) > MICRO_LIB_TESTS;
            if files > MICRO_LIB_FILES || many_tests {
                let entry = broad.entry(package).or_insert((files, Vec::new()));
                entry.0 = entry.0.max(files);
                entry.1.push(l);
            }
        }
    }
    for (package, (files, tests)) in broad {
        let mut reasons: Vec<&String> = Vec::new();
        for why in tests.iter().flat_map(|t| t.why.iter()) {
            if !reasons.contains(&why) {
                reasons.push(why);
            }
        }
        let name = if package.is_empty() { "the root package".to_string() } else { package.clone() };
        let shown: Vec<&str> = reasons.iter().take(3).map(|w| w.as_str()).collect();
        let more = if reasons.len() > 3 { format!(" and {} more", reasons.len() - 3) } else { String::new() };
        out.push(Feedback {
            kind: "broad".into(),
            tests: tests.iter().map(|t| t.id.to_string()).collect(),
            nature: format!("{} tests in {name} are built from its {files} files, so an edit to any of them picks all {} again; \
                this change {verb} them because: {}{more}.", tests.len(), tests.len(), shown.join("; ")),
            recommendation: recommend.then(|| format!("split {name} into micro-libs of related functions, each with its own tests.")),
        });
    }
    let slow: Vec<&Looked> = looked.iter().filter(|l| l.duration_ms > 5000).collect();
    if !slow.is_empty() {
        let list: Vec<String> = slow.iter().map(|l| format!("{} ({:.1} s)", l.id, l.duration_ms as f64 / 1000.0)).collect();
        out.push(Feedback {
            kind: "slow".into(),
            tests: slow.iter().map(|l| l.id.to_string()).collect(),
            nature: format!("{} tests took over 5 s: {}.", slow.len(), list.join(", ")),
            recommendation: recommend
                .then(|| format!("make {} faster or split it; a test should finish in under 5 s.", slow[0].id)),
        });
    }
    let wide: Vec<(&Looked, usize)> = looked
        .iter()
        .filter(|l| l.pytest)
        .map(|l| (l, l.rows.iter().filter(|r| r.kind == WT).count()))
        .filter(|(_, n)| *n > 200)
        .collect();
    if let Some((first, n)) = wide.first() {
        out.push(Feedback {
            kind: "wide".into(),
            tests: wide.iter().map(|(l, _)| l.id.to_string()).collect(),
            nature: format!(
                "{} tests read over 200 worktree files: {}.",
                wide.len(),
                wide.iter().map(|(l, n)| format!("{} ({n} files)", l.id)).collect::<Vec<_>>().join(", ")
            ),
            recommendation: recommend
                .then(|| format!("{} reads {n} files; test one module through its own interface.", first.id)),
        });
    }
    out.extend(unreadable_feedback(looked, recommend));
    out
}

fn unreadable_feedback(looked: &[Looked], recommend: bool) -> Vec<Feedback> {
    let mut paths: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for test in looked {
        for row in test.rows.iter().filter(|row| cjin_rows::is_unreadable(&row.hash)) {
            paths.entry(row.name.clone()).or_default().insert(test.id.to_owned());
        }
    }
    paths.into_iter().map(|(path, ids)| {
        let tests: Vec<_> = ids.into_iter().collect();
        let n = tests.len();
        let list = tests.join(", ");
        Feedback {
            kind: "unreadable".into(),
            tests,
            nature: format!("Jin may not read {path}, so the {n} tests that depend on it run fresh at every call that picks them: {list}."),
            recommendation: recommend.then(|| format!("let Jin read {path}.")),
        }
    }).collect()
}

/// The number of existing `.rs` worktree files per package folder (the nearest folder above each file with a `Cargo.toml`).
fn rust_files_by_package(rows: &[Row], packages: &std::collections::BTreeSet<String>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    let names: std::collections::BTreeSet<&str> = rows
        .iter()
        .filter(|r| r.kind == WT && r.name.ends_with(".rs") && r.hash != cjin_rows::ABSENT)
        .map(|r| r.name.as_str())
        .collect();
    for name in names {
        let mut dir = Path::new(&name).parent();
        while let Some(d) = dir {
            if packages.contains(d.to_string_lossy().as_ref()) {
                *counts.entry(d.to_string_lossy().into_owned()).or_insert(0) += 1;
                break;
            }
            dir = d.parent();
        }
    }
    counts
}

/// How many current tests each cargo package root has (a micro-lib holds at most 50).
pub fn tests_per_package(tests: &[TestCase]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for case in tests {
        if let TestKind::Cargo { root, .. } = &case.kind {
            *counts.entry(root.clone()).or_insert(0) += 1;
        }
    }
    counts
}
