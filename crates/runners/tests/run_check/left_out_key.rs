//! Spec s8: a path git was told to leave out of the folder (skip-worktree, which sparse checkout sets) keys by its
//! index entry, so a sparse folder and a full one give the same hash; a tracked file simply deleted stays left out.
// Unix only: the full folder's expected entries read an exec bit and a link from disk.
#![cfg(unix)]

use super::support::{check, TempDir};
use checks::Kind;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    assert!(Command::new("git").args(args).current_dir(dir).status().unwrap().success());
}

/// One commit holding a plain file, an executable file, a link and a file in a subfolder.
fn committed() -> TempDir {
    let dir = TempDir::new();
    fs::write(dir.path("plain.txt"), "plain\n").unwrap();
    fs::write(dir.path("run.sh"), "echo run\n").unwrap();
    fs::set_permissions(dir.path("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    symlink("plain.txt", dir.path("link")).unwrap();
    fs::create_dir(dir.path("sub")).unwrap();
    fs::write(dir.path("sub/inner.txt"), "inner\n").unwrap();
    git(&dir.path(""), &["add", "."]);
    git(&dir.path(""), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"]);
    dir
}

/// Marks `paths` skip-worktree and deletes them from disk.
fn skip_and_delete(dir: &TempDir, paths: &[&str]) {
    let mut args = vec!["update-index", "--skip-worktree", "--"];
    args.extend(paths);
    git(&dir.path(""), &args);
    for path in paths {
        fs::remove_file(dir.path(path)).unwrap();
    }
}

#[test]
fn a_left_out_path_keys_by_its_index_entry() {
    let check = check(Kind::Command, None, &["true"]);
    let mut failures = Vec::new();
    for case in ["skip_worktree", "sparse_checkout", "staged_edit", "deleted"] {
        let dir = committed();
        if case == "staged_edit" {
            fs::write(dir.path("plain.txt"), "staged\n").unwrap();
            git(&dir.path(""), &["add", "plain.txt"]);
        }
        let full = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
        match case {
            "skip_worktree" => skip_and_delete(&dir, &["plain.txt", "run.sh", "link"]),
            "sparse_checkout" => git(&dir.path(""), &["sparse-checkout", "set", "--no-cone", "/*", "!/sub/"]),
            "staged_edit" => skip_and_delete(&dir, &["plain.txt"]),
            "deleted" => fs::remove_file(dir.path("plain.txt")).unwrap(),
            _ => unreachable!(),
        }
        if case == "sparse_checkout" {
            assert!(!dir.path("sub").exists(), "sparse checkout must leave sub/ out of the folder");
        }
        let left_out = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
        if case == "deleted" {
            if left_out.hash == full.hash || left_out.entries.iter().any(|entry| entry.path == "plain.txt") {
                failures.push(format!("{case}: a deleted file without skip-worktree must stay left out"));
            }
        } else if left_out.hash != full.hash || left_out.entries != full.entries {
            failures.push(format!("{case}: full {:?}\n  left out {:?}", full.entries, left_out.entries));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
