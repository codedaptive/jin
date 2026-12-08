//! Spec s8: a folder whose jj sparse patterns leave tracked paths out keys those paths as the commit holds them, so it
//! gives the same hash as a full one; a tracked path missing inside the patterns is a deletion; and a folder holding
//! `.jj` where jj cannot run could not be read, never a pass. `absent_paths`, the decision cli's refusal is to read,
//! tells the same left-out paths from the same deletion. jj's working-copy commit `@`, not git's index, says which
//! paths there are: a path `@` holds outside the patterns is left out, on disk or not, and a path git's index holds
//! that `@` does not is the folder's own deletion, inside the patterns or out.
// Unix only: the full folder's expected entries read an exec bit and a link from disk.
#![cfg(unix)]

use super::support::{check, TempDir};
use checks::Kind;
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

fn jj_runs() -> bool {
    Command::new("jj").arg("--version").output().is_ok_and(|output| output.status.success())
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
fn a_jj_sparse_folder_keys_like_a_full_one() {
    if !jj_runs() {
        println!("skip: jj is not on PATH");
        return;
    }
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
fn a_left_out_path_edited_on_disk_keys_by_at() {
    if !jj_runs() {
        println!("skip: jj is not on PATH");
        return;
    }
    let check = check(Kind::Command, None, &["true"]);
    let dir = committed();
    let full = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    jj(&dir.path(""), &["sparse", "set", "--clear", "--add", "keep"]);
    // The setup runs no jj after the edit, and the reads pass --ignore-working-copy, so `@` never holds it.
    fs::write(dir.path("plain.txt"), "edited\n").unwrap();
    assert_eq!(fs::read_to_string(dir.path("plain.txt")).unwrap(), "edited\n");
    let read = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    let mut failures = Vec::new();
    if read.hash != full.hash || read.entries != full.entries {
        failures.push(format!(
            "expected hash {:?} and entries {:?}\n  got hash {:?} and entries {:?}",
            full.hash, full.entries, read.hash, read.entries
        ));
    }
    let left = Absence::LeftOut;
    check_absent("edited on disk", &dir, &[
        ("keepx.txt", left), ("link", left), ("plain.txt", left), ("run.sh", left), ("sub/inner.txt", left),
    ], &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_path_deleted_inside_the_patterns_is_a_deletion() {
    if !jj_runs() {
        println!("skip: jj is not on PATH");
        return;
    }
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
    if !jj_runs() {
        println!("skip: jj is not on PATH");
        return;
    }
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
    let absent = runners::absent_paths(&root);
    assert!(absent.is_err(), "absent_paths in a .jj folder jj cannot read must be an error, got {absent:?}");
}
