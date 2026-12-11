use super::support::{check, junit_check, shell, TempDir, PASSING_XML};
use checks::{Cover, Kind};
use receipts::Verdict;
use runners::{RunOptions, TestOutcome};
use std::fs;

fn assert_no_sealed_folder(dir: &TempDir) {
    assert!(fs::read_dir(dir.outside("scratch"))
        .unwrap()
        .all(|entry| !entry.unwrap().file_name().to_string_lossy().starts_with("sealed-")));
}

#[test]
fn covered_edit_breaks_run_and_keeps_exit_code() {
    let dir = TempDir::new();
    fs::write(dir.path("value.txt"), "before\n").unwrap();
    let check = check(Kind::Command, None, &shell("echo after >> value.txt", "echo after>>value.txt"));

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert_eq!(result.outcome.reason, "covered code changed during the run: value.txt");
    assert_eq!(result.outcome.exit_code, Some(0));
    assert!(result.code_before.is_some());
    assert!(result.code_after.is_some());
    assert_ne!(result.code_before, result.code_after);
}

#[test]
fn edit_outside_declared_cover_does_not_break_run() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("src")).unwrap();
    fs::write(dir.path("src/code.txt"), "code\n").unwrap();
    fs::write(dir.path("value.txt"), "before\n").unwrap();
    let mut check = check(Kind::Command, None, &shell("echo after >> value.txt", "echo after>>value.txt"));
    check.cover = Cover::Paths(vec!["src".into()]);

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(result.code_before.is_some());
    assert_eq!(result.code_before, result.code_after);
}

#[test]
fn sealed_run_passes_on_saved_copy_despite_original_edit() {
    let dir = TempDir::new();
    fs::write(dir.path("value.txt"), "good\n").unwrap();
    // The Windows form writes from inside the original, as `cd /d` takes a path with spaces unquoted, then goes back
    // to %CD%, which cmd expands when it reads the line, so it is the run's own folder.
    let mut check = check(
        Kind::Command,
        None,
        &shell(
            "echo bad > \"$ORIG/value.txt\"; grep -q good value.txt",
            "cd /d %ORIG%& echo bad>value.txt& cd /d %CD%& findstr /C:good value.txt >nul",
        ),
    );
    check.env.insert("ORIG".into(), dir.path("").to_str().unwrap().into());
    let options = RunOptions { sealed: true, ..RunOptions::default() };

    let result = dir.run_with(&check, &options);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(result.code_before.is_some());
    assert_eq!(result.code_before, result.code_after);
    assert_eq!(fs::read_to_string(dir.path("value.txt")).unwrap(), if cfg!(windows) { "bad\r\n" } else { "bad\n" });
    assert_no_sealed_folder(&dir);
}

// Unix only: it runs `sealed_index_kinds_inner`, which needs a symlink and an exec bit on disk.
#[cfg(unix)]
#[test]
fn sealed_index_preserves_kinds_with_git_modes_disabled() {
    let dir = TempDir::new();
    fs::create_dir(dir.outside("template")).unwrap();
    fs::write(dir.outside("kinds.cfg"), "[core]\n\tfileMode = false\n\tsymlinks = false\n").unwrap();
    fs::write(dir.outside("template/config"), format!("[core]\n[include]\n\tpath = {}\n", dir.outside("kinds.cfg").display())).unwrap();
    fs::write(dir.outside("global.cfg"), format!("[init]\n\ttemplateDir = {}\n", dir.outside("template").display())).unwrap();
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "item18::sealed_index_kinds_inner", "--ignored", "--nocapture"])
        .env("GIT_CONFIG_GLOBAL", dir.outside("global.cfg"))
        .output().unwrap();
    assert!(child.status.success(), "{}\n{}", String::from_utf8_lossy(&child.stdout), String::from_utf8_lossy(&child.stderr));
    assert!(String::from_utf8_lossy(&child.stdout).contains("1 passed"));
}

// Unix only: with core.fileMode and core.symlinks off, the sealed copy's index still records the link as 120000 and
// the executable on disk as 100644 (the exec bit is not read), and the covered code is the same before and after.
#[cfg(unix)]
#[test]
#[ignore = "run in a child with isolated Git configuration by sealed_index_preserves_kinds_with_git_modes_disabled"]
fn sealed_index_kinds_inner() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = TempDir::new();
    fs::write(dir.path("run.sh"), "#!/bin/sh\n").unwrap();
    fs::set_permissions(dir.path("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    symlink("run.sh", dir.path("link")).unwrap();
    let mut check = check(Kind::Command, None, &["sh", "-c", "git config --get core.fileMode > \"$OUT\" && git config --get core.symlinks >> \"$OUT\" && git ls-files -s >> \"$OUT\""]);
    check.env.insert("OUT".into(), dir.outside("index.txt").to_str().unwrap().into());
    let result = dir.run_with(&check, &RunOptions { sealed: true, ..RunOptions::default() });
    let index = fs::read_to_string(dir.outside("index.txt")).unwrap();
    let mut lines = index.lines();
    assert_eq!(lines.next(), Some("false"));
    assert_eq!(lines.next(), Some("false"));
    let records: Vec<Vec<&str>> = lines.map(|line| line.split_whitespace().collect()).collect();
    for (path, mode) in [("link", "120000"), ("run.sh", "100644")] {
        assert_eq!(records.iter().find(|record| record[3] == path).unwrap()[0], mode, "{path}");
    }
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(result.code_before.is_some());
    assert_eq!(result.code_before, result.code_after);
}

#[test]
fn sealed_run_fails_on_saved_copy_despite_original_edit() {
    let dir = TempDir::new();
    fs::write(dir.path("value.txt"), "bad\n").unwrap();
    let mut check = check(
        Kind::Command,
        None,
        &shell(
            "echo good > \"$ORIG/value.txt\"; grep -q good value.txt",
            "cd /d %ORIG%& echo good>value.txt& cd /d %CD%& findstr /C:good value.txt >nul",
        ),
    );
    check.env.insert("ORIG".into(), dir.path("").to_str().unwrap().into());
    let options = RunOptions { sealed: true, ..RunOptions::default() };

    let result = dir.run_with(&check, &options);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(fs::read_to_string(dir.path("value.txt")).unwrap(), if cfg!(windows) { "good\r\n" } else { "good\n" });
    assert_no_sealed_folder(&dir);
}

#[test]
fn sealed_run_editing_its_copy_is_broken_and_cleans_up() {
    let dir = TempDir::new();
    fs::write(dir.path("value.txt"), "before\n").unwrap();
    let check = check(Kind::Command, None, &shell("echo after >> value.txt", "echo after>>value.txt"));
    let options = RunOptions { sealed: true, ..RunOptions::default() };

    let result = dir.run_with(&check, &options);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert_eq!(result.outcome.reason, "covered code changed during the run: value.txt");
    assert_eq!(fs::read_to_string(dir.path("value.txt")).unwrap(), "before\n");
    assert_no_sealed_folder(&dir);
}

#[test]
fn sealed_run_copies_covered_paths_with_glob_characters() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("pages")).unwrap();
    fs::write(dir.path("pages/[id].txt"), "page\n").unwrap();
    fs::write(dir.path("value.txt"), "good\n").unwrap();
    let check = check(
        Kind::Command,
        None,
        &shell(
            "grep -q good value.txt && grep -q page 'pages/[id].txt'",
            "findstr /C:good value.txt >nul && findstr /C:page pages\\[id].txt >nul",
        ),
    );
    let options = RunOptions { sealed: true, ..RunOptions::default() };

    let result = dir.run_with(&check, &options);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(result.code_before.is_some());
    assert_eq!(result.code_before, result.code_after);
    assert_no_sealed_folder(&dir);
}

#[test]
fn caller_before_hash_detects_edit_before_run() {
    let dir = TempDir::new();
    fs::write(dir.path("value.txt"), "before\n").unwrap();
    let check = check(Kind::Command, None, &shell("true", "exit 0"));
    let before = runners::cover::read_covered_code(&check, &dir.path("")).unwrap();
    let hash = before.hash.clone();
    fs::write(dir.path("value.txt"), "after\n").unwrap();
    let options = RunOptions { before: Some(before), ..RunOptions::default() };

    let result = dir.run_with(&check, &options);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert_eq!(result.outcome.reason, "covered code changed during the run: value.txt");
    assert_eq!(result.code_before, Some(hash));
}

#[test]
fn covered_edit_keeps_junit_entries_and_exit_code() {
    let dir = TempDir::new();
    fs::write(dir.path("value.txt"), "before\n").unwrap();
    fs::write(dir.path("fixture.xml"), PASSING_XML).unwrap();
    let check = junit_check(
        "echo after >> value.txt; cp fixture.xml results.xml",
        "echo after>>value.txt& copy /Y fixture.xml results.xml >nul",
    );

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert_eq!(result.outcome.reason, "covered code changed during the run: value.txt");
    assert_eq!(result.outcome.exit_code, Some(0));
    assert_eq!(result.entries.len(), 1);
    assert_eq!(result.entries[0].name, "passes_again");
    assert_eq!(result.entries[0].outcome, TestOutcome::Passed);
}
