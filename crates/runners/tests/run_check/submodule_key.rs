use super::support::{check, shell, TempDir};
use checks::{Cover, Kind};
use receipts::Verdict;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    assert!(Command::new("git").args(args).current_dir(dir).status().unwrap().success());
}

fn checked_out_submodule() -> TempDir {
    let dir = TempDir::new();
    let source = dir.outside("subsrc");
    fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q"]);
    fs::write(source.join("file.txt"), "hello\n").unwrap();
    // Unix only: the mode the chmod row changes from; off Unix no mode bits are read from disk.
    #[cfg(unix)]
    fs::set_permissions(source.join("file.txt"), fs::Permissions::from_mode(0o644)).unwrap();
    git(&source, &["add", "file.txt"]);
    git(&source, &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"]);
    git(&dir.path(""), &["-c", "protocol.file.allow=always", "submodule", "add", source.to_str().unwrap(), "sub"]);
    git(&dir.path(""), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "add submodule"]);
    dir
}

fn submodule_case(case: &str) {
    let dir = checked_out_submodule();
    if case == "nested_edit" || case == "nested_add" {
        fs::create_dir(dir.path("sub/inner")).unwrap();
        git(&dir.path("sub/inner"), &["init", "-q"]);
        fs::write(dir.path("sub/inner/file.txt"), "before\n").unwrap();
        if case == "nested_edit" {
            git(&dir.path("sub/inner"), &["add", "file.txt"]);
            git(&dir.path("sub/inner"), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"]);
        }
    }
    if case == "chmod" {
        git(&dir.path("sub"), &["config", "core.fileMode", "false"]);
    }
    let check = check(Kind::Command, None, &["true"]);
    let clean = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    match case {
        "tracked" => fs::write(dir.path("sub/file.txt"), "edited\n").unwrap(),
        "untracked" => fs::write(dir.path("sub/new.txt"), "new\n").unwrap(),
        "nested" => {
            fs::create_dir(dir.path("sub/nested")).unwrap();
            git(&dir.path("sub/nested"), &["init", "-q"]);
            fs::write(dir.path("sub/nested/file.txt"), "nested\n").unwrap();
        }
        #[cfg(unix)]
        "dangling" => symlink("missing-target", dir.path("sub/dangling")).unwrap(),
        #[cfg(unix)]
        "chmod" => fs::set_permissions(dir.path("sub/file.txt"), fs::Permissions::from_mode(0o755)).unwrap(),
        "nested_edit" => fs::write(dir.path("sub/inner/file.txt"), "after\n").unwrap(),
        "nested_add" => fs::write(dir.path("sub/inner/second.txt"), "second\n").unwrap(),
        _ => unreachable!(),
    }
    let changed = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(clean, changed, "{case} submodule change must change the covered hash");
}

macro_rules! submodule_cases {
    ($($(#[$attr:meta])* $name:ident: $case:literal),+ $(,)?) => {
        $($(#[$attr])* #[test] fn $name() { submodule_case($case); })+
    };
}

submodule_cases! {
    req4_tracked_submodule_edit: "tracked",
    req4_untracked_submodule_file: "untracked",
    req4_nested_repository: "nested",
    // Unix only: a test cannot assume the privilege Windows needs to create a symlink.
    #[cfg(unix)]
    req4_dangling_symlink: "dangling",
    // Unix only: off Unix no exec bit is read from disk.
    #[cfg(unix)]
    req4_submodule_chmod_with_filemode_disabled: "chmod",
    req4_nested_repository_edit: "nested_edit",
    req4_nested_repository_without_commit_add_file: "nested_add",
}

// Unix only: off Unix no exec bit is read from disk.
#[cfg(unix)]
#[test]
fn req4_executable_bit_with_filemode_disabled() {
    let dir = TempDir::new();
    git(&dir.path(""), &["config", "core.fileMode", "false"]);
    fs::write(dir.path("run.sh"), "echo hello\n").unwrap();
    fs::set_permissions(dir.path("run.sh"), fs::Permissions::from_mode(0o644)).unwrap();
    git(&dir.path(""), &["add", "run.sh"]);
    git(&dir.path(""), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "add script"]);

    let check = check(Kind::Command, None, &["true"]);
    let clean = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    fs::set_permissions(dir.path("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    let changed = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(clean, changed, "chmod must change the covered hash even with core.fileMode=false");
}

fn committed_outer_repo() -> TempDir {
    let dir = TempDir::new();
    fs::write(dir.path("outer.txt"), "outer\n").unwrap();
    git(&dir.path(""), &["add", "outer.txt"]);
    git(&dir.path(""), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"]);
    dir
}

#[test]
fn req4fix_top_level_nested_repository_without_commit() {
    let dir = committed_outer_repo();
    git(&dir.path(""), &["init", "-q", "nested"]);
    fs::write(dir.path("nested/file.txt"), "before\n").unwrap();
    let check = check(Kind::Command, None, &shell("true", "exit 0"));
    let before = runners::cover::read_covered_code(&check, &dir.path(""));
    assert!(before.is_ok(), "covered code should be readable: {:?}", before.as_ref().err());
    let before = before.unwrap().hash;
    fs::write(dir.path("nested/second.txt"), "second\n").unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(before, after);
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
}

#[test]
fn req4fix_top_level_nested_repository_with_commit() {
    let dir = committed_outer_repo();
    git(&dir.path(""), &["init", "-q", "nested"]);
    fs::write(dir.path("nested/file.txt"), "before\n").unwrap();
    git(&dir.path("nested"), &["add", "file.txt"]);
    git(&dir.path("nested"), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"]);
    let check = check(Kind::Command, None, &shell("true", "exit 0"));
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    fs::write(dir.path("nested/file.txt"), "after\n").unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(before, after);
}

#[test]
fn req4fix_declared_submodule_without_commit_errors() {
    let dir = committed_outer_repo();
    git(&dir.path(""), &["init", "-q", "sub"]);
    git(&dir.path(""), &["update-index", "--add", "--cacheinfo", "160000,1111111111111111111111111111111111111111,sub"]);
    let check = check(Kind::Command, None, &shell("true", "exit 0"));
    let error = runners::cover::read_covered_code(&check, &dir.path("")).unwrap_err();
    assert!(error.contains("no commit at HEAD"), "{error}");
}

#[test]
fn req4fix_staged_file_in_nested_repository_without_commit() {
    let dir = committed_outer_repo();
    git(&dir.path(""), &["init", "-q", "nested"]);
    fs::write(dir.path("nested/a.txt"), "one\n").unwrap();
    git(&dir.path("nested"), &["add", "a.txt"]);
    let check = check(Kind::Command, None, &shell("true", "exit 0"));
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    fs::write(dir.path("nested/a.txt"), "two\n").unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(before, after);
}

#[test]
fn req4fix2_plain_dir_replacing_tracked_file() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("src")).unwrap();
    fs::create_dir(dir.path("docs")).unwrap();
    fs::write(dir.path("src/x.rs"), "original\n").unwrap();
    fs::write(dir.path("docs/d.md"), "original\n").unwrap();
    git(&dir.path(""), &["add", "src/x.rs", "docs/d.md"]);
    git(&dir.path(""), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"]);
    fs::remove_file(dir.path("src/x.rs")).unwrap();
    fs::create_dir(dir.path("src/x.rs")).unwrap();
    fs::write(dir.path("src/x.rs/inner.txt"), "before\n").unwrap();
    let mut check = check(Kind::Command, None, &["true"]);
    check.cover = Cover::Paths(vec!["src".into()]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    fs::write(dir.path("docs/d.md"), "edited\n").unwrap();
    let outside = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_eq!(before, outside, "outside edit must not change covered hash");
    fs::write(dir.path("src/x.rs/inner.txt"), "after\n").unwrap();
    let inside = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(outside, inside, "inside edit must change covered hash");
}

#[test]
fn req4fix2_uninitialised_declared_submodule() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("docs")).unwrap();
    fs::write(dir.path("docs/d.md"), "original\n").unwrap();
    git(&dir.path(""), &["add", "docs/d.md"]);
    git(&dir.path(""), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"]);
    fs::create_dir(dir.path("sub")).unwrap();
    git(&dir.path(""), &["update-index", "--add", "--cacheinfo", "160000,1111111111111111111111111111111111111111,sub"]);
    let mut check = check(Kind::Command, None, &["true"]);
    check.cover = Cover::Paths(vec!["sub".into()]);
    let before = runners::cover::read_covered_code(&check, &dir.path(""));
    assert!(before.is_ok(), "covered code should be readable: {:?}", before.as_ref().err());
    let before = before.unwrap().hash;
    fs::write(dir.path("docs/d.md"), "edited\n").unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_eq!(before, after, "outside edit must not change covered hash");
    git(&dir.path(""), &["update-index", "--cacheinfo", "160000,2222222222222222222222222222222222222222,sub"]);
    let repinned = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(after, repinned, "changing the submodule pin must change covered hash");
}

#[test]
fn req4fix3_absent_declared_submodule_repin() {
    let dir = committed_outer_repo();
    git(&dir.path(""), &["update-index", "--add", "--cacheinfo", "160000,1111111111111111111111111111111111111111,sub"]);
    let mut check = check(Kind::Command, None, &["true"]);
    check.cover = Cover::Paths(vec!["sub".into()]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    git(&dir.path(""), &["update-index", "--cacheinfo", "160000,2222222222222222222222222222222222222222,sub"]);
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(before, after, "repinning an absent submodule must change the hash");
}

#[test]
fn req4fix3_checked_out_submodule_keys_by_head() {
    let dir = checked_out_submodule();
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    git(&dir.path(""), &["update-index", "--cacheinfo", "160000,2222222222222222222222222222222222222222,sub"]);
    let repinned = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_eq!(before, repinned, "index pin alone must not change a checked-out submodule hash");
    fs::write(dir.path("sub/file.txt"), "new commit\n").unwrap();
    git(&dir.path("sub"), &["add", "file.txt"]);
    git(&dir.path("sub"), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "next"]);
    let committed = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(repinned, committed, "a new submodule HEAD must change the hash");
}

#[test]
fn req4fix3_submodule_folder_replaced_by_file() {
    let dir = checked_out_submodule();
    fs::remove_dir_all(dir.path("sub")).unwrap();
    fs::write(dir.path("sub"), "x\n").unwrap();
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    fs::write(dir.path("sub"), "y\n").unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(before, after);
}

// Unix only: a test cannot assume the privilege Windows needs to create a symlink.
#[cfg(unix)]
#[test]
fn req4fix3_submodule_folder_replaced_by_symlink() {
    let dir = checked_out_submodule();
    fs::remove_dir_all(dir.path("sub")).unwrap();
    symlink("target-a", dir.path("sub")).unwrap();
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    fs::remove_file(dir.path("sub")).unwrap();
    symlink("target-b", dir.path("sub")).unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(before, after);
}

#[test]
fn req4fix3_gitlink_staged_for_removal() {
    let dir = checked_out_submodule();
    git(&dir.path(""), &["rm", "-q", "--cached", "sub"]);
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    fs::write(dir.path("sub/file.txt"), "edited\n").unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(before, after);
}

#[test]
fn req4fix3_tracked_file_replaced_by_nested_repository() {
    let dir = committed_outer_repo();
    fs::write(dir.path("x.txt"), "outer\n").unwrap();
    git(&dir.path(""), &["add", "x.txt"]);
    git(&dir.path(""), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "add file"]);
    fs::remove_file(dir.path("x.txt")).unwrap();
    git(&dir.path(""), &["init", "-q", "x.txt"]);
    fs::write(dir.path("x.txt/inner.txt"), "before\n").unwrap();
    git(&dir.path("x.txt"), &["add", "inner.txt"]);
    git(&dir.path("x.txt"), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"]);
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    assert_eq!(before.entries.iter().filter(|entry| entry.path == "x.txt").count(), 1);
    fs::write(dir.path("x.txt/inner.txt"), "after\n").unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(before.hash, after);
    git(&dir.path("x.txt"), &["add", "inner.txt"]);
    git(&dir.path("x.txt"), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "clean"]);
    let clean = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    git(&dir.path("x.txt"), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "--allow-empty", "-qm", "next"]);
    let next = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(clean, next, "a commit alone must change the hash");
}

#[test]
fn req4fix3_nested_repository_commit_moves_hash() {
    let dir = committed_outer_repo();
    git(&dir.path(""), &["init", "-q", "nested"]);
    fs::write(dir.path("nested/file.txt"), "initial\n").unwrap();
    git(&dir.path("nested"), &["add", "file.txt"]);
    git(&dir.path("nested"), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"]);
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    git(&dir.path("nested"), &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "--allow-empty", "-qm", "next"]);
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_ne!(before, after, "a commit alone must change the hash");
}

#[test]
fn req4fix3_declared_folder_with_files_is_an_error() {
    let dir = committed_outer_repo();
    fs::create_dir(dir.path("sub")).unwrap();
    fs::write(dir.path("sub/plain.txt"), "before\n").unwrap();
    git(&dir.path(""), &["update-index", "--add", "--cacheinfo", "160000,1111111111111111111111111111111111111111,sub"]);
    let mut check = check(Kind::Command, None, &["true"]);
    check.cover = Cover::Paths(vec!["sub".into()]);
    let result = runners::cover::read_covered_code(&check, &dir.path(""));
    assert!(result.is_err(), "nonempty folder without a checkout must be an error");
    let error = result.unwrap_err();
    assert!(error.contains("not a checkout"), "{error}");
}

#[test]
fn req4fix3_declared_folder_with_empty_git_dir_is_an_error() {
    let dir = committed_outer_repo();
    fs::create_dir(dir.path("sub")).unwrap();
    fs::create_dir(dir.path("sub/.git")).unwrap();
    fs::write(dir.path("sub/file.txt"), "before\n").unwrap();
    git(&dir.path(""), &["update-index", "--add", "--cacheinfo", "160000,1111111111111111111111111111111111111111,sub"]);
    let mut check = check(Kind::Command, None, &["true"]);
    check.cover = Cover::Paths(vec!["sub".into()]);
    let result = runners::cover::read_covered_code(&check, &dir.path(""));
    assert!(result.is_err(), "nonempty folder without a checkout must be an error");
    let error = result.unwrap_err();
    assert!(error.contains("not a checkout"), "{error}");
}
