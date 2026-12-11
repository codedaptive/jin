//! Spec s8: git paths outside sparse patterns key by the index, even when present on disk.

use super::support::{check, git, TempDir};
use checks::{Kind, RepoReader};
use receipts::{EntryContent, Verdict};
use runners::{Absence, EntriesReader, RunOptions};
use std::fs;
use std::process::Command;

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

pub(super) fn submodule_repo() -> (TempDir, String) {
    let dir = TempDir::new();
    let source = TempDir::new();
    fs::write(source.path("file.txt"), "initial\n").unwrap();
    git(&source, &["add", "."]);
    git(&source, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
    git(&dir, &["-c", "protocol.file.allow=always", "submodule", "add", source.path("").to_str().unwrap(), "sub"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "submodule"]);
    let output = Command::new("git").args(["rev-parse", "HEAD:sub"]).current_dir(dir.path("")).output().unwrap();
    assert!(output.status.success());
    (dir, String::from_utf8(output.stdout).unwrap().trim().to_owned())
}

pub(super) fn move_submodule(dir: &TempDir) {
    fs::write(dir.path("sub/file.txt"), "next\n").unwrap();
    git(dir, &["-C", "sub", "add", "file.txt"]);
    git(dir, &["-C", "sub", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "next"]);
}

#[test]
fn left_out_submodule_keys_by_index_gitlink() {
    let (dir, pin) = submodule_repo();
    fs::create_dir(dir.path("out")).unwrap();
    fs::write(dir.path("out/x.txt"), "outside\n").unwrap();
    git(&dir, &["add", "out/x.txt"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "outside"]);
    let check = check(Kind::Command, None, &["true"]);
    let full = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    git(&dir, &["sparse-checkout", "set", "--no-cone", "/*", "!/sub", "!/out/"]);
    let absent = runners::absent_paths(&dir.path("")).unwrap();
    assert!(absent.contains(&("sub".to_owned(), Absence::LeftOut)), "sub must be left out: {absent:?}");
    assert!(absent.contains(&("out/x.txt".to_owned(), Absence::LeftOut)), "out/x.txt must be left out: {absent:?}");
    move_submodule(&dir);
    let actual = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    assert_eq!(actual.entries.iter().find(|entry| entry.path == "sub").unwrap().content,
        EntryContent::Submodule { commit: pin, uncommitted: vec![] });
    assert_eq!(actual.hash, full.hash);
}

#[test]
fn left_out_check_file_reads_index_text() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("pkg")).unwrap();
    fs::write(dir.path("pkg/jin.toml"), "committed\n").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
    git(&dir, &["sparse-checkout", "set", "--no-cone", "/*", "!/pkg/"]);
    fs::create_dir_all(dir.path("pkg")).unwrap();
    fs::write(dir.path("pkg/jin.toml"), "disk edit\n").unwrap();
    let root = dir.path("");
    let folder = runners::read_folder(&root).unwrap();
    let reader = EntriesReader::at(&root, folder.entries());
    assert_eq!(reader.read_file("pkg/jin.toml").unwrap(), b"committed\n");
}

#[test]
fn left_out_manifest_keys_package_cover_by_index() {
    let (dir, check) = super::package_cover::workspace();
    git(&dir, &["add", "."]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
    let full = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    git(&dir, &["sparse-checkout", "set", "--no-cone", "/*", "!/crates/app/"]);
    fs::create_dir_all(dir.path("crates/app")).unwrap();
    fs::write(dir.path("crates/app/Cargo.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    let actual = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    assert_eq!(actual.hash, full.hash, "package cover must follow the index manifest");
}

#[test]
fn left_out_sealed_copy_holds_index_bytes() {
    let dir = committed();
    git(&dir, &["sparse-checkout", "set", "--no-cone", "/*", "!/sub/"]);
    fs::create_dir_all(dir.path("sub")).unwrap();
    fs::write(dir.path("sub/inner.txt"), "disk edit\n").unwrap();
    let check = check(Kind::Command, None, &super::support::shell(
        // No `/X`: on Windows it did not match the fixture's LF line "inner\n"; "disk edit" still does not match.
        "test \"$(cat sub/inner.txt)\" = inner", "findstr /C:inner sub\\inner.txt >nul"));
    let result = dir.run_with(&check, &RunOptions { sealed: true, ..RunOptions::default() });
    let log = fs::read_to_string(dir.outside("output.log")).unwrap_or_default();
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}\n{log}", result.outcome.reason);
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
