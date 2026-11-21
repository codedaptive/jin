use std::fs;

use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use receipts::Verdict;

#[test]
fn status_proven_on_this_code_does_not_change_git_status() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    let before = repo.git(&["status", "--porcelain"]);
    assert_eq!(before.code, Some(0));
    let (code, out, err) = repo.run(&["status"]);
    let after = repo.git(&["status", "--porcelain"]);
    assert_eq!(after.code, Some(0));
    assert_eq!(after.stdout, before.stdout);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(&id) && out.contains("proven") && out.contains("on this code"), "{out}");
}

#[test]
fn status_names_changed_and_untracked_files() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("src/a.txt", "two\n");
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains(&format!("src/a.txt changed since receipt {id} (proven)")), "{out}");
    assert_eq!(out.lines().last(), Some("next: tn run"));
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("\"changed\":[\"src/a.txt\"]") && out.contains("\"exit\":6"), "{out}");
    repo.write("src/b.txt", "new\n");
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("src/a.txt") && out.contains("src/b.txt"), "{out}");
}

#[test]
fn status_rebuilds_deleted_store() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    fs::remove_dir_all(repo.0.join(".tensile")).unwrap();
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(&id), "{out}");
    assert!(repo.0.join(".tensile").is_dir());
}

#[test]
fn status_failed_receipt() {
    let repo = Scratch::fixture();
    publish_receipt(&repo.0, CHECK, Verdict::Failed, &[]);
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 1, "{out} {err}");
    assert!(out.contains("failed"), "{out}");
}

#[test]
fn status_without_receipt() {
    let repo = Scratch::fixture();
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("no receipt for this code"), "{out}");
}

#[test]
fn status_reports_gone_tests_without_losing_proof() {
    let repo = Scratch::fixture();
    publish_receipt(&repo.0, CHECK, Verdict::Proven, &["t_beta"]);
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("t_beta"), "{out}");
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("\"gone\":[\"t_beta\"]") && out.contains("\"exit\":0"), "{out}");
}

#[test]
fn status_selects_check_by_id() {
    let repo = Scratch::fixture();
    publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    for (selector, expected) in [("nosuch", 2), ("demo", 0)] {
        let (code, out, err) = repo.run(&["status", selector]);
        assert_eq!(code, expected, "{selector}: {out} {err}");
    }
}

#[test]
fn status_names_changed_definition() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("tensile.toml", &CHECK.replace("git status", "git log"));
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains(&format!("definition changed since receipt {id}")), "{out}");
}
