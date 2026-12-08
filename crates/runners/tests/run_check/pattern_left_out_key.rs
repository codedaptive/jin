//! Spec s8: git paths outside sparse patterns key by the index, even when present on disk.

use super::support::{check, git, TempDir};
use checks::Kind;
use runners::Absence;
use std::fs;

fn committed() -> TempDir {
    let dir = TempDir::new();
    fs::write(dir.path("plain.txt"), "plain\n").unwrap();
    fs::create_dir(dir.path("sub")).unwrap();
    fs::write(dir.path("sub/inner.txt"), "inner\n").unwrap();
    fs::write(dir.path("sub/other.txt"), "other\n").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
    dir
}

#[test]
fn a_path_the_patterns_leave_out_keys_by_its_index_even_on_disk() {
    let check = check(Kind::Command, None, &["true"]);
    let mut failures = Vec::new();
    for staged in [false, true] {
        let dir = committed();
        if staged {
            fs::write(dir.path("sub/inner.txt"), "staged\n").unwrap();
            git(&dir, &["add", "sub/inner.txt"]);
        }
        let full = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
        git(&dir, &["sparse-checkout", "set", "--no-cone", "/*", "!/sub/"]);
        fs::create_dir_all(dir.path("sub")).unwrap();
        fs::write(dir.path("sub/inner.txt"), "disk edit\n").unwrap();
        assert!(!dir.path("sub/other.txt").exists());
        let actual = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
        let absent = runners::absent_paths(&dir.path("")).unwrap();
        if actual.hash != full.hash || actual.entries != full.entries {
            failures.push(format!("staged={staged}: index content did not key the present left-out path"));
        }
        if !absent.contains(&("sub/inner.txt".to_owned(), Absence::LeftOut)) {
            failures.push(format!("staged={staged}: present left-out path missing from absent_paths: {absent:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_bit_only_path_is_read_as_it_stands() {
    let dir = committed();
    let check = check(Kind::Command, None, &["true"]);
    let full = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    git(&dir, &["update-index", "--skip-worktree", "plain.txt"]);
    fs::write(dir.path("plain.txt"), "edited\n").unwrap();
    let edited = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    assert_ne!(edited.hash, full.hash);
    assert_ne!(
        edited.entries.iter().find(|entry| entry.path == "plain.txt").unwrap(),
        full.entries.iter().find(|entry| entry.path == "plain.txt").unwrap()
    );
}
