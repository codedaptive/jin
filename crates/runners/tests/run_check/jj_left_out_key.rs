//! Spec s8: jj sparse paths held by `@` are left out and keyed by `@`, whether on disk or not. A tracked path
//! missing inside the patterns, or held by git's index but not by `@` outside the patterns, is a deletion.
//! `absent_paths` reports the same distinction; a folder holding `.jj` where jj cannot run cannot be read.
// Unix only: the full folder's expected entries read an exec bit and a link from disk.
#![cfg(unix)]

use super::support::{check, require_jj, TempDir};
use checks::{Kind, RepoReader};
use receipts::EntryContent;
use runners::Absence;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use std::process::Command;

// Every setting the setup relies on is passed with --config, so no user or team config changes what it builds; the
// code under test runs only `sparse list` and `log -T commit_id`, which no config changes.
const JJ_CONFIG: [&str; 6] = [
    "--config",
    "user.name=t",
    "--config",
    "user.email=t@example.invalid",
    "--config",
    "snapshot.auto-track=all()",
];

fn jj(dir: &Path, args: &[&str]) {
    let output = Command::new("jj").args(JJ_CONFIG).args(args).current_dir(dir).output().unwrap();
    assert!(output.status.success(), "jj {args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
}

/// A colocated jj repository whose one commit holds a plain file, an executable file, a link, two subfolders and
/// `keepx.txt`, which a pattern `keep` does not take (jj matches whole path components).
fn committed() -> TempDir {
    let dir = TempDir::new();
    let root = dir.path("");
    jj(&root, &["git", "init", "--colocate"]);
    fs::write(dir.path("plain.txt"), "plain\n").unwrap();
    fs::write(dir.path("run.sh"), "echo run\n").unwrap();
    fs::set_permissions(dir.path("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    symlink("plain.txt", dir.path("link")).unwrap();
    fs::create_dir(dir.path("sub")).unwrap();
    fs::write(dir.path("sub/inner.txt"), "inner\n").unwrap();
    fs::create_dir(dir.path("keep")).unwrap();
    fs::write(dir.path("keep/k.txt"), "k\n").unwrap();
    fs::write(dir.path("keepx.txt"), "x\n").unwrap();
    jj(&root, &["commit", "-m", "initial"]);
    dir
}

#[test]
fn left_out_jj_gitlink_keys_by_at() {
    require_jj();
    let (dir, pin) = super::pattern_left_out_key::submodule_repo();
    let root = dir.path("");
    fs::write(dir.path("keep.txt"), "keep\n").unwrap();
    jj(&root, &["git", "init", "--colocate"]);
    jj(&root, &["commit", "-m", "keep"]);
    let check = check(Kind::Command, None, &["true"]);
    let full = runners::cover::read_covered_code(&check, &root).unwrap();
    jj(&root, &["sparse", "set", "--clear", "--add", "keep.txt"]);
    let absent = runners::absent_paths(&root).unwrap();
    assert!(absent.contains(&("sub".to_owned(), Absence::LeftOut)), "sub must be left out: {absent:?}");
    super::pattern_left_out_key::move_submodule(&dir);
    let actual = runners::cover::read_covered_code(&check, &root).unwrap();
    assert_eq!(actual.entries.iter().find(|entry| entry.path == "sub").unwrap().content,
        EntryContent::Submodule { commit: pin, uncommitted: vec![] });
    assert_eq!(actual.hash, full.hash);
}

#[test]
fn left_out_jj_sealed_submodule_keeps_at_pin() {
    require_jj();
    let (dir, at_pin) = super::pattern_left_out_key::submodule_repo();
    let root = dir.path("");
    fs::write(dir.path("keep.txt"), "keep\n").unwrap();
    jj(&root, &["git", "init", "--colocate"]);
    jj(&root, &["commit", "-m", "keep"]);
    jj(&root, &["sparse", "set", "--clear", "--add", "keep.txt"]);
    super::pattern_left_out_key::move_submodule(&dir);
    let other = Command::new("git").args(["-C", "sub", "rev-parse", "HEAD"]).current_dir(&root).output().unwrap();
    assert!(other.status.success());
    let index_pin = String::from_utf8(other.stdout).unwrap().trim().to_owned();
    assert_ne!(at_pin, index_pin);
    fs::remove_dir_all(dir.path("sub")).unwrap();
    super::support::git(&dir, &["update-index", "--cacheinfo", &format!("160000,{index_pin},sub")]);

    let at = Command::new("jj").args(JJ_CONFIG).args(["--ignore-working-copy", "log", "--no-graph", "-r", "@", "-T", "commit_id"])
        .current_dir(&root).output().unwrap();
    assert!(at.status.success(), "{}", String::from_utf8_lossy(&at.stderr));
    let at_commit = String::from_utf8(at.stdout).unwrap();
    let tree = Command::new("git").args(["ls-tree", at_commit.trim(), "sub"]).current_dir(&root).output().unwrap();
    assert!(tree.status.success());
    assert_eq!(String::from_utf8(tree.stdout).unwrap().trim(), format!("160000 commit {at_pin}\tsub"));
    let index = Command::new("git").args(["ls-files", "-s", "sub"]).current_dir(&root).output().unwrap();
    assert!(index.status.success());
    assert_eq!(String::from_utf8(index.stdout).unwrap().trim(), format!("160000 {index_pin} 0\tsub"));
    assert!(!dir.path("sub").exists());
    let absent = runners::absent_paths(&root).unwrap();
    assert!(absent.contains(&("sub".to_owned(), Absence::LeftOut)), "sub must be left out: {absent:?}");

    let check = check(Kind::Command, None, &["true"]);
    let covered = runners::cover::read_covered_code(&check, &root).unwrap();
    assert_eq!(covered.entries.iter().find(|entry| entry.path == "sub").unwrap().content,
        EntryContent::Submodule { commit: at_pin, uncommitted: vec![] });
    let result = dir.run_with(&check, &runners::RunOptions { sealed: true, ..runners::RunOptions::default() });
    assert_eq!(result.outcome.verdict, receipts::Verdict::Proven, "{}", result.outcome.reason);
}

#[test]
fn a_jj_sparse_folder_keys_like_a_full_one() {
    require_jj();
    let check = check(Kind::Command, None, &["true"]);
    let dir = committed();
    let full = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    jj(&dir.path(""), &["sparse", "set", "--clear", "--add", "keep"]);
    let gone = ["sub", "plain.txt", "keepx.txt"];
    assert!(gone.iter().all(|path| !dir.path(path).exists()), "jj sparse must leave {gone:?} out");
    let sparse = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    assert!(
        sparse.hash == full.hash && sparse.entries == full.entries,
        "full {:?}\n  sparse {:?}",
        full.entries,
        sparse.entries
    );
}

#[test]
fn a_left_out_path_held_by_at_keys_by_at() {
    require_jj();
    let check = check(Kind::Command, None, &["true"]);
    let mut failures = Vec::new();
    let left = Absence::LeftOut;
    for (case, on_disk) in [("edited on disk", true), ("off disk", false)] {
        let dir = committed();
        let full = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
        jj(&dir.path(""), &["sparse", "set", "--clear", "--add", "keep"]);
        assert!(!dir.path("plain.txt").exists(), "{case}: sparse set must leave the file out");
        if on_disk {
            // No jj runs after this edit, so `@` still holds the original bytes.
            fs::write(dir.path("plain.txt"), "edited\n").unwrap();
        }
        let read = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
        if read.hash != full.hash || read.entries != full.entries {
            failures.push(format!("{case}: expected {full:?}\n  got {read:?}"));
        }
        check_absent(case, &dir, &[
            ("keepx.txt", left), ("link", left), ("plain.txt", left), ("run.sh", left), ("sub/inner.txt", left),
        ], &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn left_out_jj_check_file_reads_at_text() {
    require_jj();
    let dir = committed();
    let root = dir.path("");
    fs::create_dir(dir.path("pkg")).unwrap();
    fs::write(dir.path("pkg/jin.toml"), "committed\n").unwrap();
    jj(&root, &["commit", "-m", "check file"]);
    jj(&root, &["sparse", "set", "--clear", "--add", "keep"]);
    assert!(!dir.path("pkg/jin.toml").exists());
    fs::create_dir_all(dir.path("pkg")).unwrap();
    // The edit is outside the sparse patterns and the jj reads below pass --ignore-working-copy, so they do not record
    // it and `@` still holds the committed bytes.
    fs::write(dir.path("pkg/jin.toml"), "disk edit\n").unwrap();
    let folder = runners::read_folder(&root).unwrap();
    let reader = runners::EntriesReader::at(&root, folder.entries());
    assert_eq!(reader.read_file("pkg/jin.toml").unwrap(), b"committed\n");
}

#[test]
fn a_path_deleted_inside_the_patterns_is_a_deletion() {
    require_jj();
    let check = check(Kind::Command, None, &["true"]);
    let mut failures = Vec::new();
    let (left, deleted) = (Absence::LeftOut, Absence::Deleted);
    let sub_absent = [
        ("keep/k.txt", deleted),
        ("keepx.txt", left),
        ("link", left),
        ("plain.txt", left),
        ("run.sh", left),
        ("sub/inner.txt", left),
    ];
    for (case, absent) in [("full_patterns", &[("keep/k.txt", deleted)][..]), ("sub_left_out", &sub_absent[..])] {
        let dir = committed();
        let full = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
        if case == "sub_left_out" {
            jj(&dir.path(""), &["sparse", "set", "--clear", "--add", "keep"]);
        }
        // The setup runs no jj after the delete, and the reads pass --ignore-working-copy, so `@` never holds it.
        fs::remove_file(dir.path("keep/k.txt")).unwrap();
        let read = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
        let expected: Vec<_> = full.entries.iter().filter(|entry| entry.path != "keep/k.txt").cloned().collect();
        if read.hash == full.hash || read.entries != expected {
            failures.push(format!("{case}: expected {expected:?}\n  read {:?}", read.entries));
        }
        // cli's refusal is to decide by absent_paths: the same paths left out, and the deletion a deletion.
        check_absent(case, &dir, absent, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Pushes a failure unless `absent_paths` lists exactly `expected`, in any order.
fn check_absent(case: &str, dir: &TempDir, expected: &[(&str, Absence)], failures: &mut Vec<String>) {
    let mut expected: Vec<(String, Absence)> = expected.iter().map(|(path, why)| ((*path).to_owned(), *why)).collect();
    expected.sort_by(|left, right| left.0.cmp(&right.0));
    match runners::absent_paths(&dir.path("")) {
        Ok(mut got) => {
            got.sort_by(|left, right| left.0.cmp(&right.0));
            if got != expected {
                failures.push(format!("{case}: absent_paths expected {expected:?}\n  got {got:?}"));
            }
        }
        Err(err) => failures.push(format!("{case}: absent_paths failed: {err}")),
    }
}

/// Whether git's index lists `path` (`git ls-files --error-unmatch`).
fn git_lists(dir: &TempDir, path: &str) -> bool {
    let args = ["ls-files", "--error-unmatch", path];
    Command::new("git").args(args).current_dir(dir.path("")).output().unwrap().status.success()
}

#[test]
fn jj_commit_not_git_index_decides_what_is_left_out() {
    require_jj();
    let check = check(Kind::Command, None, &["true"]);
    let mut failures = Vec::new();
    let left = Absence::LeftOut;
    let base = [("keepx.txt", left), ("link", left), ("plain.txt", left), ("run.sh", left)];
    let with_extra = [&base[..], &[("extra/e.txt", left), ("sub/inner.txt", left)]].concat();
    // `@` no longer holds sub/inner.txt: the folder's own deletion, outside the patterns too (spec s8).
    let without_inner = [&base[..], &[("sub/inner.txt", Absence::Deleted)]].concat();
    // (case, the path it adds, or deletes when it is sub/inner.txt, whether git's index then lists it, the expected
    // absent_paths). jj writes a path new in `@` into git's index as a placeholder entry, so the first row drops it
    // with `git rm --cached` to hold it in the commit alone; the second keeps jj's own state.
    let cases = [
        ("in_commit_not_in_git_index", "extra/e.txt", false, &with_extra[..]),
        ("in_commit_jj_placeholder_in_git_index", "extra/e.txt", true, &with_extra[..]),
        ("in_git_index_not_in_commit", "sub/inner.txt", true, &without_inner[..]),
    ];
    for (case, path, git_must_list, absent) in cases {
        let dir = committed();
        let root = dir.path("");
        if path == "sub/inner.txt" {
            fs::remove_file(dir.path(path)).unwrap();
        } else {
            fs::create_dir(dir.path("extra")).unwrap();
            fs::write(dir.path(path), "e\n").unwrap();
        }
        // Patterns `.`: an added file keys from disk, a deleted one is not hashed.
        let full = runners::cover::read_covered_code(&check, &root).unwrap();
        // Snapshots the add or the delete into `@`, then leaves everything outside `keep` off disk.
        jj(&root, &["sparse", "set", "--clear", "--add", "keep"]);
        if !git_must_list {
            let drop = ["rm", "--cached", "-q", path];
            assert!(Command::new("git").args(drop).current_dir(&root).status().unwrap().success());
        }
        if git_lists(&dir, path) != git_must_list {
            failures.push(format!("{case}: precondition: git's index lists {path} must be {git_must_list}"));
            continue;
        }
        if dir.path(path).exists() {
            failures.push(format!("{case}: precondition: {path} must be off disk"));
            continue;
        }
        match runners::cover::read_covered_code(&check, &root) {
            Ok(read) if read.hash == full.hash && read.entries == full.entries => {}
            read => failures.push(format!("{case}: expected {:?}\n  read {read:?}", full.entries)),
        }
        check_absent(case, &dir, absent, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_jj_folder_where_jj_cannot_run_is_an_error() {
    let check = check(Kind::Command, None, &["true"]);
    let dir = TempDir::new();
    fs::write(dir.path("plain.txt"), "plain\n").unwrap();
    let root = dir.path("");
    let commit = ["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"];
    for args in [&["add", "."][..], &commit] {
        assert!(Command::new("git").args(args).current_dir(&root).status().unwrap().success());
    }
    fs::create_dir(dir.path(".jj")).unwrap();
    let read = runners::cover::read_covered_code(&check, &root);
    assert!(read.is_err(), "a .jj folder jj cannot read must be an error, got {read:?}");
    let kind = runners::cover::read_folder_typed(&root).err().map(|error| error.kind);
    let wanted = Some(runners::cover::ReadErrorKind::AbsentListing);
    assert_eq!(kind, wanted, "the absent-path listing is the step that fails");
    let absent = runners::absent_paths(&root);
    assert!(absent.is_err(), "absent_paths in a .jj folder jj cannot read must be an error, got {absent:?}");
}
