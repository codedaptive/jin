// Unix only: these cases need executable mode bits and real symlinks on disk.
#![cfg(unix)]

use super::support::{check, git, TempDir};
use checks::Kind;
use receipts::EntryContent;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};

#[test]
fn filemode_off_tracked_chmod_keeps_key() {
    let dir = TempDir::new();
    git(&dir, &["config", "core.fileMode", "false"]);
    fs::write(dir.path("run.sh"), "echo hello\n").unwrap();
    fs::set_permissions(dir.path("run.sh"), fs::Permissions::from_mode(0o644)).unwrap();
    git(&dir, &["add", "run.sh"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    fs::set_permissions(dir.path("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    assert!(
        matches!(after.entries.iter().find(|entry| entry.path == "run.sh").map(|entry| &entry.content),
            Some(EntryContent::File { executable: false, .. })),
        "filemode_off_tracked_chmod_keeps_key: run.sh must be a non-executable file"
    );
    assert_eq!(before, after.hash, "tracked filemode off: chmod must not change the key");
}

#[test]
fn filemode_off_index_link_checked_out_as_file_keeps_key() {
    let dir = TempDir::new();
    git(&dir, &["config", "core.symlinks", "true"]);
    fs::write(dir.path("run.sh"), "echo hello\n").unwrap();
    symlink("run.sh", dir.path("link")).unwrap();
    git(&dir, &["add", "run.sh", "link"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    git(&dir, &["config", "core.symlinks", "false"]);
    fs::remove_file(dir.path("link")).unwrap();
    fs::write(dir.path("link"), "run.sh").unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    assert_eq!(after.entries.iter().find(|entry| entry.path == "link").map(|entry| &entry.content),
        Some(&EntryContent::Link { target: "run.sh".into() }), "symlinks off: index link remains a link");
    assert_eq!(before, after.hash, "symlinks off: checkout representation must not change the key");
}

#[test]
fn inner_repository_symlinks_off_keeps_link_key() {
    let mut failures = Vec::new();
    for (row, submodule) in [("submodule", true), ("nested repository", false)] {
        let result = std::panic::catch_unwind(|| {
            let dir = TempDir::new();
            git(&dir, &["config", "core.symlinks", "true"]);
            let source = if submodule { dir.outside("subsrc") } else { dir.path("nested") };
            fs::create_dir(&source).unwrap();
            let source_arg = source.to_str().unwrap();
            git(&dir, &["-C", source_arg, "init", "-q"]);
            git(&dir, &["-C", source_arg, "config", "core.symlinks", "true"]);
            fs::write(source.join("run.sh"), "echo hello\n").unwrap();
            symlink("run.sh", source.join("link")).unwrap();
            git(&dir, &["-C", source_arg, "add", "run.sh", "link"]);
            git(&dir, &["-C", source_arg, "-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "inner"]);
            let inner = if submodule {
                git(&dir, &["-c", "protocol.file.allow=always", "submodule", "add", source_arg, "sub"]);
                "sub"
            } else {
                fs::write(dir.path("outer.txt"), "outer\n").unwrap();
                git(&dir, &["add", "outer.txt"]);
                "nested"
            };
            git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "outer"]);
            git(&dir, &["-C", inner, "config", "core.symlinks", "true"]);
            let check = check(Kind::Command, None, &["true"]);
            let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
            git(&dir, &["-C", inner, "config", "core.symlinks", "false"]);
            fs::remove_file(dir.path(&format!("{inner}/link"))).unwrap();
            fs::write(dir.path(&format!("{inner}/link")), "run.sh").unwrap();
            let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
            assert_eq!(before, after, "{row}: symlinks off must keep the link key");
        });
        if result.is_err() {
            eprintln!("{row}: FAIL");
            failures.push(row);
        } else {
            eprintln!("{row}: PASS");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn filemode_off_nested_untracked_chmod_keeps_key() {
    let dir = TempDir::new();
    fs::write(dir.path("outer.txt"), "outer\n").unwrap();
    git(&dir, &["add", "outer.txt"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "outer"]);
    git(&dir, &["init", "-q", "nested"]);
    git(&dir, &["-C", "nested", "config", "core.fileMode", "false"]);
    fs::write(dir.path("nested/tracked.txt"), "nested\n").unwrap();
    git(&dir, &["-C", "nested", "add", "tracked.txt"]);
    git(&dir, &["-C", "nested", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "nested"]);
    fs::write(dir.path("nested/new.sh"), "echo new\n").unwrap();
    fs::set_permissions(dir.path("nested/new.sh"), fs::Permissions::from_mode(0o644)).unwrap();
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    fs::set_permissions(dir.path("nested/new.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    assert!(
        matches!(after.entries.iter().find(|entry| entry.path == "nested").map(|entry| &entry.content),
            Some(EntryContent::Submodule { uncommitted, .. })
                if uncommitted.windows(b"new.sh\0f".len()).any(|bytes| bytes == b"new.sh\0f")),
        "filemode_off_nested_untracked_chmod_keeps_key: nested/new.sh must be an untracked non-executable file"
    );
    assert_eq!(before, after.hash, "nested untracked filemode off: chmod must not change the key");
    git(&dir, &["-C", "nested", "add", "new.sh"]);
    let output = std::process::Command::new("git")
        .args(["-C", "nested", "ls-files", "-s", "new.sh"])
        .current_dir(dir.path(""))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", dir.outside("no-global-config"))
        .env("HOME", dir.outside("scratch"))
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output().unwrap();
    assert!(output.status.success(), "nested ls-files: {}", String::from_utf8_lossy(&output.stderr));
    let index = String::from_utf8(output.stdout).unwrap();
    assert_eq!(index.split_whitespace().next(), Some("100644"),
        "git add with core.fileMode off stores a new file as 100644, so the key must not take the disk bit");
}

#[test]
fn filemode_off_inner_repository_chmod_follows_its_own_filemode() {
    let mut failures = Vec::new();
    for (row, submodule, filemode) in [
        ("submodule off", true, false),
        ("submodule on", true, true),
        ("nested repository off", false, false),
        ("nested repository on", false, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = TempDir::new();
            let inner = if submodule {
                let source = dir.outside("subsrc");
                fs::create_dir(&source).unwrap();
                git(&dir, &["-C", source.to_str().unwrap(), "init", "-q"]);
                fs::write(source.join("tracked.txt"), "inner\n").unwrap();
                fs::set_permissions(source.join("tracked.txt"), fs::Permissions::from_mode(0o644)).unwrap();
                git(&dir, &["-C", source.to_str().unwrap(), "add", "tracked.txt"]);
                git(&dir, &["-C", source.to_str().unwrap(), "-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "inner"]);
                git(&dir, &["-c", "protocol.file.allow=always", "submodule", "add", source.to_str().unwrap(), "sub"]);
                git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "outer"]);
                "sub"
            } else {
                fs::write(dir.path("outer.txt"), "outer\n").unwrap();
                git(&dir, &["add", "outer.txt"]);
                git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "outer"]);
                git(&dir, &["init", "-q", "nested"]);
                fs::write(dir.path("nested/tracked.txt"), "inner\n").unwrap();
                fs::set_permissions(dir.path("nested/tracked.txt"), fs::Permissions::from_mode(0o644)).unwrap();
                git(&dir, &["-C", "nested", "add", "tracked.txt"]);
                git(&dir, &["-C", "nested", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "inner"]);
                "nested"
            };
            git(&dir, &["-C", inner, "config", "core.fileMode", if filemode { "true" } else { "false" }]);
            let check = check(Kind::Command, None, &["true"]);
            let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
            fs::set_permissions(dir.path(&format!("{inner}/tracked.txt")), fs::Permissions::from_mode(0o755)).unwrap();
            let after = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
            if filemode {
                assert_ne!(before, after, "{row}: chmod must change the key");
            } else {
                assert_eq!(before, after, "{row}: chmod must keep the key");
            }
        });
        if result.is_err() {
            eprintln!("{row}: FAIL");
            failures.push(row);
        } else {
            eprintln!("{row}: PASS");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn filemode_off_skip_worktree_chmod_is_clean() {
    let dir = TempDir::new();
    git(&dir, &["config", "core.fileMode", "false"]);
    fs::write(dir.path("run.sh"), "echo hello\n").unwrap();
    fs::set_permissions(dir.path("run.sh"), fs::Permissions::from_mode(0o644)).unwrap();
    git(&dir, &["add", "run.sh"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
    git(&dir, &["update-index", "--skip-worktree", "run.sh"]);
    fs::set_permissions(dir.path("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(runners::folder_clean(&dir.path("")), Ok(true), "skip-worktree filemode off: chmod is not an edit");
}
