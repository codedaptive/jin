// codechi:test zit
use cjin_repo::{FileStates, Files, Repository};
use cjin_repo_git::Git;
use cjin_rows::blob_id;
use cjin_runner::RunFault;
use std::path::Path;
use std::process::Command;
mod common;
use common::git;

fn check(repo: &dyn Repository, top: &Path, expected: &Files) {
    let files = repo.files(top).unwrap();
    assert_eq!(files.tracked, expected.tracked);
    assert_eq!(files.visible, expected.visible);
    assert_eq!(files.ignored, expected.ignored);
}

#[test]
fn visible_adds_only_unignored_files() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    std::fs::create_dir_all(top.join("build/sub")).unwrap();
    for name in ["tracked", "new", "ignored", "build/a", "build/sub/b"] {
        std::fs::write(top.join(name), "data").unwrap();
    }
    git(top, &["init", "-q"]);
    git(top, &["add", "tracked"]);
    std::fs::write(top.join(".git/info/exclude"), "tracked\nignored\nbuild/\n").unwrap();
    let files = Files {
        tracked: ["tracked".into()].into(),
        visible: ["tracked".into(), "new".into()].into(),
        ignored: ["ignored".into(), "build/a".into(), "build/sub/b".into()].into(),
    };
    check(&repo_fake::Fake(files.clone(), FileStates::default(), Default::default()), top, &files);
    check(&Git, top, &files);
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
    check_states(&repo_fake::Fake(Files::default(), expected(), committed().into()), top);
}

/// What `file_states_at` answers for the commit `states_fixture` makes.
fn committed() -> std::collections::BTreeMap<String, FileStates> {
    let states = FileStates([
        ("zone/kept", blob_id(b"kept")),
        ("zone/edited", blob_id(b"before")),
        ("zone/gone", blob_id(b"gone")),
        ("zone/left", blob_id(b"left in the index")),
        ("zone/tool", format!("{}+x", blob_id(b"run"))),
        ("other/file", blob_id(b"other")),
    ].into_iter().map(|(p, s)| (p.to_string(), s)).collect());
    [("HEAD".to_string(), states)].into()
}

fn check_revision(repo: &dyn Repository, top: &Path) {
    let base = repo.file_states_at(top, "HEAD").unwrap();
    assert_eq!(base, committed()["HEAD"]);
    let now = repo.file_states(top).unwrap();
    let changed: Vec<&String> = now.0.keys().chain(base.0.keys()).filter(|p| now.file(p) != base.file(p)).collect();
    let mut changed: Vec<&str> = changed.into_iter().map(String::as_str).collect();
    changed.sort();
    changed.dedup();
    assert_eq!(changed, ["zone/edited", "zone/gone", "zone/new"]);
    assert!(matches!(repo.file_states_at(top, "no-such-revision"),
        Err(RunFault::Failed(text)) if text.contains("no-such-revision is not a revision here")));
}

#[test]
fn a_revisions_file_states_are_written_as_the_worktrees_are() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    check_revision(&Git, top);
    check_revision(&repo_fake::Fake(Files::default(), expected(), committed().into()), top);
}

#[cfg(unix)]
#[test]
fn file_states_gives_a_mode_000_file_unreadable_after_status_and_keeps_the_rest() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    git(top, &["status", "--porcelain"]);
    let edited = top.join("zone/edited");
    std::fs::set_permissions(&edited, std::fs::Permissions::from_mode(0o000)).unwrap();
    let answer = Git.file_states(top);
    std::fs::set_permissions(&edited, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(answer.is_ok(), "unreadable file must produce a state: {answer:?}");
    let states = answer.unwrap();
    assert_eq!(states.file("zone/edited"), cjin_rows::UNREADABLE);
    for (path, state) in expected().0 {
        if path != "zone/edited" {
            assert_eq!(states.file(&path), state, "{path}");
        }
    }
}

#[cfg(unix)]
#[test]
fn file_states_gives_a_file_under_an_unsearchable_folder_as_unreadable() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    let locked = top.join("zone/locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::write(locked.join("inner"), "inner").unwrap();
    git(top, &["add", "zone/locked/inner"]);
    git(top, &["commit", "-q", "-m", "locked file"]);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let answer = Git.file_states(top);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(answer.is_ok(), "unsearchable folder must produce a state: {answer:?}");
    let states = answer.unwrap();
    assert_eq!(states.file("zone/locked/inner"), cjin_rows::UNREADABLE);
    assert_eq!(states.file("zone/kept"), blob_id(b"kept"));
}

#[test]
fn file_states_gives_a_tracked_file_replaced_by_a_folder_as_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    let kept = top.join("zone/kept");
    std::fs::remove_file(&kept).unwrap();
    std::fs::create_dir(&kept).unwrap();
    std::fs::write(kept.join("x"), "x").unwrap();
    let answer = Git.file_states(top);
    assert!(answer.is_ok(), "folder must produce a state: {answer:?}");
    assert_eq!(answer.unwrap().file("zone/kept"), cjin_rows::UNREADABLE);
}

#[cfg(unix)]
#[test]
fn file_states_reports_link_loop_as_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    std::os::unix::fs::symlink("b", top.join("zone/a")).unwrap();
    std::os::unix::fs::symlink("a", top.join("zone/b")).unwrap();
    let answer = Git.file_states(top);
    assert!(answer.is_ok(), "link loop must produce states: {answer:?}");
    let states = answer.unwrap();
    for path in ["zone/a", "zone/b"] {
        assert_eq!(states.file(path), cjin_rows::UNREADABLE, "{path}");
    }
}

#[cfg(unix)]
#[test]
fn file_states_keeps_the_link_state_of_a_link_through_a_non_folder() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    std::os::unix::fs::symlink("../other/file/x", top.join("zone/through")).unwrap();
    let answer = Git.file_states(top);
    assert!(answer.is_ok(), "link through a non-folder must produce a state: {answer:?}");
    assert_eq!(answer.unwrap().file("zone/through"), format!("{}@", blob_id(b"../other/file/x")), "parent is not a folder");
}

#[cfg(unix)]
#[test]
fn file_states_reports_fifo_as_unreadable_without_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    let fifo = top.join("zone/edited");
    std::fs::remove_file(&fifo).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let (send, recv) = std::sync::mpsc::channel();
    let top = top.to_owned();
    std::thread::spawn(move || { send.send(Git.file_states(&top)).unwrap(); });
    let answer = recv.recv_timeout(std::time::Duration::from_secs(10));
    assert!(answer.is_ok(), "tracked fifo must not block file_states");
    let answer = answer.unwrap();
    assert!(answer.is_ok(), "tracked fifo must produce a state: {answer:?}");
    assert_eq!(answer.unwrap().file("zone/edited"), cjin_rows::UNREADABLE, "tracked fifo");
}

#[cfg(unix)]
#[test]
fn file_states_reports_link_to_fifo_as_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().join("repo");
    std::fs::create_dir(&top).unwrap();
    states_fixture(&top);
    let fifo = dir.path().join("fifo");
    assert!(std::process::Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    std::os::unix::fs::symlink(&fifo, top.join("zone/pipe-link")).unwrap();
    let (send, recv) = std::sync::mpsc::channel();
    std::thread::spawn(move || { send.send(Git.file_states(&top)).unwrap(); });
    let answer = recv.recv_timeout(std::time::Duration::from_secs(10));
    assert!(answer.is_ok(), "fifo link must not block file_states");
    let answer = answer.unwrap();
    assert!(answer.is_ok(), "fifo link must produce a state: {answer:?}");
    assert_eq!(answer.unwrap().file("zone/pipe-link"), cjin_rows::UNREADABLE, "fifo link");
}

#[cfg(unix)]
#[test]
fn a_link_whose_target_is_missing_keeps_its_link_state() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    std::os::unix::fs::symlink("nowhere", top.join("zone/dangling")).unwrap();
    let link = format!("{}@", blob_id(b"nowhere"));
    for stage in ["untracked", "tracked"] {
        if stage == "tracked" {
            git(top, &["add", "zone/dangling"]);
            git(top, &["commit", "-q", "-m", "a committed dangling link"]);
        }
        let states = Git.file_states(top);
        assert!(states.is_ok(), "{stage}: {states:?}");
        assert_eq!(states.unwrap().file("zone/dangling"), link, "{stage}");
    }
}

#[test]
fn a_revisions_paths_are_read_as_git_stores_them() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let quoted = "zone/quote\"d";
    let odd = ["zone/caf\u{e9}.txt", "zone/two words", quoted];
    std::fs::create_dir_all(top.join("zone")).unwrap();
    for name in &odd[..2] {
        std::fs::write(top.join(name), name).unwrap();
    }
    git(top, &["init", "-q"]);
    git(top, &["add", "."]);
    std::fs::write(top.join("quoted-body"), quoted).unwrap();
    let blob = git(top, &["hash-object", "-w", "quoted-body"]);
    std::fs::remove_file(top.join("quoted-body")).unwrap();
    git(top, &["-c", "core.protectNTFS=false", "update-index", "--add", "--cacheinfo", &format!("100644,{blob},{quoted}")]);
    git(top, &["-c", "core.protectNTFS=false", "commit", "-q", "-m", "odd"]);
    let states = Git.file_states_at(top, "HEAD").unwrap();
    assert_eq!(states.0.keys().map(String::as_str).collect::<Vec<_>>(), {
        let mut sorted = odd.to_vec();
        sorted.sort();
        sorted
    });
    let tree = cjin_repo_git::read_tree(top, "HEAD").unwrap();
    assert!(odd.iter().all(|name| tree.states.contains_key(*name)), "{:?}", tree.states.keys());
}

#[test]
fn a_revisions_top_folder_members_are_keyed_dot() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    std::fs::create_dir_all(top.join("zone/sub")).unwrap();
    for name in ["top", "zone/file", "zone/sub/deep"] {
        std::fs::write(top.join(name), "data").unwrap();
    }
    git(top, &["init", "-q"]);
    git(top, &["add", "."]);
    git(top, &["commit", "-q", "-m", "one"]);
    let tree = cjin_repo_git::read_tree(top, "HEAD").unwrap();
    assert_eq!(tree.members.get("."), Some(&["top".into(), "zone".into()].into()));
    assert!(!tree.members.contains_key(""));
    assert_eq!(tree.members.get("zone"), Some(&["file".into(), "sub".into()].into()));
    assert_eq!(tree.members.get("zone/sub"), Some(&["deep".into()].into()));
}

#[test]
fn blobs_answer_ok_with_the_blobs_held_and_an_unreadable_repository_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    git(top, &["init", "-q"]);
    std::fs::write(top.join("a"), "one\ntwo\n").unwrap();
    std::fs::write(top.join("b"), "no line end").unwrap();
    let a = blob_id(b"one\ntwo\n");
    let b = blob_id(b"no line end");
    git(top, &["add", "a", "b"]);
    let tree = Command::new("git").arg("write-tree").current_dir(top).output().unwrap();
    let tree = String::from_utf8(tree.stdout).unwrap().trim().to_string();
    let missing = "0123456789012345678901234567890123456789".to_string();
    let ids = [a.clone(), tree, missing, b.clone(), "not-an-id".into()];
    let held: std::collections::BTreeMap<String, Vec<u8>> =
        [(a, b"one\ntwo\n".to_vec()), (b, b"no line end".to_vec())].into();
    assert_eq!(Git.blobs(top, &ids).unwrap(), held);
    let fake = repo_fake::Fake(Files::default(), FileStates::default(), Default::default());
    assert_eq!(fake.blobs(top, &ids).unwrap(), std::collections::BTreeMap::new());
    let elsewhere = tempfile::tempdir().unwrap();
    assert!(Git.blobs(elsewhere.path(), &ids).is_err());
}

#[test]
fn a_sparse_folders_left_out_files_are_the_skip_worktree_entries_only() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    states_fixture(top);
    assert_eq!(Git.left_out_files(top).unwrap(), ["zone/left".to_string()].into());
}
