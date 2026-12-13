use cjin_repo::{Files, Repository};
use cjin_repo_git::Git;
use std::path::Path;
use std::process::Command;

fn check(repo: &dyn Repository, top: &Path) {
    let files = repo.files(top).unwrap();
    assert_eq!(files.tracked, ["tracked".into()].into());
    assert_eq!(files.visible, ["tracked".into(), "new".into()].into());
}

#[test]
fn visible_adds_only_unignored_files() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    for name in ["tracked", "new", "ignored"] {
        std::fs::write(top.join(name), "data").unwrap();
    }
    for args in [vec!["init", "-q"], vec!["add", "tracked"]] {
        assert!(Command::new("git").args(args).current_dir(top).status().unwrap().success());
    }
    std::fs::write(top.join(".git/info/exclude"), "ignored\n").unwrap();
    check(&Git, top);
    check(&repo_fake::Fake(Files { tracked: ["tracked".into()].into(), visible: ["tracked".into(), "new".into()].into() }), top);
}
