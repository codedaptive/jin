use std::fs;

use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use receipts::Verdict;

#[test]
fn proven_reads_head_and_full_hash_without_store() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.commit("receipts");
    let head = repo.head();
    for commit in ["HEAD", head.as_str()] {
        let (code, out, err) = repo.run(&["proven", commit]);
        assert_eq!(code, 0, "{commit}: {out} {err}");
        assert!(out.contains(&id), "{out}");
    }
    fs::remove_dir_all(repo.0.join(".tensile")).unwrap();
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(&id), "{out}");
}

#[test]
fn proven_answers_for_the_commit_not_the_working_folder() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.commit("receipts");
    repo.write("src/a.txt", "two\n");
    repo.write("src/b.txt", "untracked\n");
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(&id), "{out}");
}

#[test]
fn proven_sealed_counts_only_sealed_runs() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.commit("unsealed receipt");
    let (code, out, err) = repo.run(&["proven", "HEAD", "--sealed"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains(&format!("receipt {id} is not of a sealed run: tn run --sealed demo")), "{out}");
}

#[test]
fn proven_rejects_unknown_commit() {
    let repo = Scratch::fixture();
    repo.commit("initial");
    let (code, out, err) = repo.run(&["proven", "nosuch"]);
    assert_eq!(code, 2, "{out} {err}");
}

#[test]
fn proven_committed_failed_receipt() {
    let repo = Scratch::fixture();
    publish_receipt(&repo.0, CHECK, Verdict::Failed, &[]);
    repo.commit("failed receipt");
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 1, "{out} {err}");
}

#[test]
fn proven_committed_without_receipt() {
    let repo = Scratch::fixture();
    repo.commit("without receipt");
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 6, "{out} {err}");
}
