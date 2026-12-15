// codechi:test zit
use cjin_repo::{FileStates, Files, Repository};
use cjin_repo_git::Git;
use cjin_rows::blob_id;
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
    let files = Files { tracked: ["tracked".into()].into(), visible: ["tracked".into(), "new".into()].into() };
    check(&repo_fake::Fake(files, FileStates::default()), top);
}

/// What `file_states` answers for the worktree `states_fixture` makes.
fn expected() -> FileStates {
    FileStates([
        ("zone/kept", blob_id(b"kept")),
        ("zone/edited", blob_id(b"after")),
        ("zone/gone", "-".into()),
        ("zone/left", blob_id(b"left in the index")),
        ("zone/tool", format!("{}+x", blob_id(b"run"))),
        ("zone/new", blob_id(b"new")),
        ("other/file", blob_id(b"other")),
    ].into_iter().map(|(p, s)| (p.to_string(), s)).collect())
}

fn git(top: &Path, args: &[&str]) {
    let status = Command::new("git").args(["-c", "user.name=F", "-c", "user.email=f@example.invalid"]).args(args).current_dir(top).status();
    assert!(status.unwrap().success(), "git {args:?}");
}

/// A worktree with a kept, an edited, a deleted, a left-out (sparse), an executable, a new and an ignored file.
fn states_fixture(top: &Path) {
    std::fs::create_dir_all(top.join("zone")).unwrap();
    std::fs::create_dir_all(top.join("other")).unwrap();
    for (name, text) in [("zone/kept", "kept"), ("zone/edited", "before"), ("zone/gone", "gone"), ("zone/left", "left in the index"),
        ("zone/tool", "run"), ("other/file", "other")] {
        std::fs::write(top.join(name), text).unwrap();
    }
    git(top, &["init", "-q"]);
    git(top, &["add", "."]);
    git(top, &["update-index", "--chmod=+x", "zone/tool"]);
    git(top, &["commit", "-q", "-m", "one"]);
    git(top, &["update-index", "--skip-worktree", "zone/left"]);
    std::fs::remove_file(top.join("zone/left")).unwrap();
    std::fs::remove_file(top.join("zone/gone")).unwrap();
    std::fs::write(top.join("zone/edited"), "after").unwrap();
    std::fs::write(top.join("zone/new"), "new").unwrap();
    std::fs::write(top.join("zone/ignored"), "ignored").unwrap();
    std::fs::write(top.join(".git/info/exclude"), "zone/ignored\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(top.join("zone/tool"), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn check_states(repo: &dyn Repository, top: &Path) {
    let states = repo.file_states(top).unwrap();
    assert_eq!(states, expected());
    assert_eq!(states.file("zone/left"), blob_id(b"left in the index"));
    assert_eq!(states.file("nowhere"), "-");
    let zone = states.code_hash(&["zone".into()]);
    assert_eq!(zone, states.code_hash(&["zone/".into()]));
    assert_ne!(zone, states.code_hash(&["".into()]));
    let mut other = states.clone();
    other.0.insert("other/file".into(), blob_id(b"changed"));
    assert_eq!(other.code_hash(&["zone".into()]), zone);
    other.0.insert("zone/new".into(), blob_id(b"changed"));
    assert_ne!(other.code_hash(&["zone".into()]), zone);
}

#[test]
fn file_states_are_the_index_with_worktree_edits_and_a_left_out_file_is_its_index_entry() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    check_states(&Git, top);
    check_states(&repo_fake::Fake(Files::default(), expected()), top);
}

#[cfg(unix)]
#[test]
fn an_unreadable_file_is_an_error_never_absent() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    let edited = top.join("zone/edited");
    std::fs::set_permissions(&edited, std::fs::Permissions::from_mode(0o000)).unwrap();
    let unreadable = std::fs::read(&edited).is_err();
    let answer = Git.file_states(top);
    std::fs::set_permissions(&edited, std::fs::Permissions::from_mode(0o644)).unwrap();
    if unreadable {
        let error = answer.unwrap_err();
        assert!(error.contains("zone/edited cannot be read"), "{error}");
    }
}
