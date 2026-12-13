//! Inefficient-test feedback (spec section 11).

use crate::rows::{Row, WT};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

/// A micro-lib's size: more source files or tests than this in one crate makes its tests broad.
const MICRO_LIB_FILES: usize = 20;
const MICRO_LIB_TESTS: usize = 50;

/// One test the feedback looks at: its id, its registration rows, how long it took, and why it was picked.
pub struct Looked<'a> {
    pub id: &'a str,
    pub rows: &'a [Row],
    pub duration_ms: i64,
    pub why: &'a [String],
    pub pytest: bool,
}

/// One kind of inefficiency: the tests, the nature (always given) and the recommendation (None when `jin.toml`
/// turns recommendations off).
pub struct Feedback {
    pub kind: String,
    pub tests: Vec<String>,
    pub nature: String,
    pub recommendation: Option<String>,
}

impl Feedback {
    /// The two lines the model reads.
    pub fn text(&self) -> String {
        let head = if self.kind == "deep" {
            format!("code slop warning: test too deep. Potential bad code structure detected.\n{}", self.nature)
        } else {
            format!("inefficient tests detected: {}", self.nature)
        };
        match &self.recommendation {
            Some(r) => format!("{head}\nrecommendation: {r}"),
            None => head,
        }
    }

    pub fn json(&self) -> serde_json::Value {
        json!({"kind": self.kind, "tests": self.tests, "nature": self.nature, "recommendation": self.recommendation})
    }
}

/// The feedback on `looked` (tests that `verb`: "ran" or "would run"): broad crates, slow tests, wide reads.
/// `tests_per_package` counts the current tests of each package root; `top` resolves package folders.
pub fn feedback(looked: &[Looked], verb: &str, tests_per_package: &BTreeMap<String, usize>, top: &Path, recommend: bool) -> Vec<Feedback> {
    let mut out = Vec::new();
    let mut broad: BTreeMap<String, (usize, Vec<&Looked>)> = BTreeMap::new();
    for l in looked {
        for (package, files) in rust_files_by_package(l.rows, top) {
            let many_tests = tests_per_package.get(&package).copied().unwrap_or(0) > MICRO_LIB_TESTS;
            if files > MICRO_LIB_FILES || many_tests {
                let entry = broad.entry(package).or_insert((files, Vec::new()));
                entry.0 = entry.0.max(files);
                entry.1.push(l);
            }
        }
    }
    for (package, (files, tests)) in broad {
        let edited: std::collections::BTreeSet<&String> = tests.iter().flat_map(|t| t.why.iter()).filter(|w| *w != "new test").collect();
        let name = if package.is_empty() { "the root package".to_string() } else { package.clone() };
        out.push(Feedback {
            kind: "broad".into(),
            tests: tests.iter().map(|t| t.id.to_string()).collect(),
            nature: match edited.len() {
                0 => format!("{} tests in {name} rerun when any of its {files} files changes; {verb} {} new tests.", tests.len(), tests.len()),
                n => format!("{} tests in {name} rerun when any of its {files} files changes; this change edited {n} files and {verb} {} tests.", tests.len(), tests.len()),
            },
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
            recommendation: recommend.then(|| format!("make {} faster or split it; a test should finish in under 5 s.", slow[0].id)),
        });
    }
    let wide: Vec<(&Looked, usize)> = looked.iter().filter(|l| l.pytest).map(|l| (l, l.rows.iter().filter(|r| r.kind == WT).count())).filter(|(_, n)| *n > 200).collect();
    if let Some((first, n)) = wide.first() {
        out.push(Feedback {
            kind: "wide".into(),
            tests: wide.iter().map(|(l, _)| l.id.to_string()).collect(),
            nature: format!("{} tests read over 200 worktree files: {}.", wide.len(), wide.iter().map(|(l, n)| format!("{} ({n} files)", l.id)).collect::<Vec<_>>().join(", ")),
            recommendation: recommend.then(|| format!("{} reads {n} files; test one module through its own interface.", first.id)),
        });
    }
    out
}

/// The number of existing `.rs` worktree files per package folder (the nearest folder above each file with a `Cargo.toml`).
fn rust_files_by_package(rows: &[Row], top: &Path) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    let distinct: std::collections::BTreeSet<&Row> = rows.iter().filter(|r| r.kind == WT && r.name.ends_with(".rs") && r.hash != crate::repo::ABSENT).collect();
    let names: std::collections::BTreeSet<&str> = distinct.iter().map(|r| r.name.as_str()).collect();
    for row in names.into_iter().map(|name| Row::new(WT, name, "")) {
        let name = row.name.clone();
        let mut dir = Path::new(&name).parent();
        while let Some(d) = dir {
            if top.join(d).join("Cargo.toml").is_file() {
                *counts.entry(d.to_string_lossy().into_owned()).or_insert(0) += 1;
                break;
            }
            dir = d.parent();
        }
    }
    counts
}
