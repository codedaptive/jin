// codechi:test rit
//! Run the actual batches with cjin as the outer runner. Each selected test has its own deadline.

mod batches;
mod fixture;
mod project;
mod report;
use fixture::Repo;
use project::Language::{self, Python, Rust};
use std::collections::BTreeSet;

/// Consume exactly the unseen test ids, including the newly selected reader after an edit.
fn run_batch(repo: &Repo, pending: &mut BTreeSet<String>) {
    let before = pending.len();
    let expected = before.min(60);
    let exit = if before > expected { 5 } else { 0 };
    let out = repo.text(&["prove"], exit);
    println!("{out}");
    assert!(out.contains(&format!("This change needs {before} tests, about")), "{out}");
    assert!(out.contains(&format!("{expected} ran, {} remaining. exit {exit}", before - expected)), "{out}");
    for line in out.lines().filter(|l| l.starts_with("ran pass ")) {
        let id = line.split_whitespace().nth(3).unwrap();
        assert!(pending.remove(id), "duplicate or unexpected {id}: {out}");
    }
    assert_eq!(pending.len(), before - expected, "{out}");
}

fn main() {
    let language = match std::env::args().nth(1).as_deref() {
        None => Rust,
        Some("python") => Python,
        other => panic!("unknown runner {other:?}"),
    };
    let repo = batches::change(language, false);
    let mut pending = batches::plan(&repo, 61);
    run_batch(&repo, &mut pending);
    language.value(&repo, 2);
    assert!(pending.insert(language.id("one")));
    run_batch(&repo, &mut pending);
    assert!(pending.is_empty());
    repo.prove(62, &[]);

    let repo = batches::change(language, true);
    let mut pending = batches::plan(&repo, 121);
    for remaining in [121, 61, 1] {
        assert_eq!(pending.len(), remaining);
        repo.json(&["proven", "HEAD"], 1);
        run_batch(&repo, &mut pending);
    }
    assert!(pending.is_empty());
    let gate = repo.text(&["proven", "HEAD"], 0);
    println!("{gate}");
    assert!(gate.contains("122 tests pass"), "{gate}");
}
