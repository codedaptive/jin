use super::support::{check, script, TempDir};
#[cfg(unix)]
use super::support::git;
use checks::Kind;
use receipts::Verdict;
use runners::RunOptions;
use std::fs;
use std::process::Command;

#[test]
fn relative_program_runs_in_check_folder() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path("sub/scripts")).unwrap();
    script(&dir.path(if cfg!(windows) { "sub/scripts/x" } else { "sub/scripts/x.sh" }), "exit 0\n", "exit /b 0\r\n");
    for args in [
        &["add", "-A"][..],
        &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "-m", "fixture"][..],
    ] {
        let output = Command::new("git").args(args).current_dir(dir.path("")).output().unwrap();
        assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
    let program = if cfg!(windows) { "./scripts/x.cmd" } else { "./scripts/x.sh" };
    let mut check = check(Kind::Command, None, &[program]);
    check.file = "sub/jin.toml".into();

    let mut failures = Vec::new();
    for (label, options) in [
        ("plain", RunOptions::default()),
        ("sealed", RunOptions { sealed: true, ..RunOptions::default() }),
    ] {
        let result = dir.run_with(&check, &options);
        if result.outcome.verdict != Verdict::Proven {
            failures.push(format!("{label}: {:?}: {}", result.outcome.verdict, result.outcome.reason));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn relative_program_without_exec_bit_is_broken() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new();
    fs::create_dir_all(dir.path("sub/scripts")).unwrap();
    script(&dir.path("sub/scripts/x.sh"), "exit 0\n", "");
    fs::set_permissions(dir.path("sub/scripts/x.sh"), fs::Permissions::from_mode(0o644)).unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "fixture"]);
    let mut check = check(Kind::Command, None, &["./scripts/x.sh"]);
    check.file = "sub/jin.toml".into();
    let result = dir.run_with(&check, &RunOptions::default());
    assert_eq!(result.outcome.verdict, Verdict::Broken);
    assert_eq!(result.outcome.reason, "./scripts/x.sh is in the repository but cannot be executed");
}

#[cfg(unix)]
#[test]
fn relative_program_with_missing_interpreter_is_broken() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new();
    fs::create_dir_all(dir.path("sub/scripts")).unwrap();
    fs::write(dir.path("sub/scripts/x.sh"), "#!/nonexistent/jin-no-such-interpreter\nexit 0\n").unwrap();
    fs::set_permissions(dir.path("sub/scripts/x.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "fixture"]);
    let mut check = check(Kind::Command, None, &["./scripts/x.sh"]);
    check.file = "sub/jin.toml".into();
    let result = dir.run_with(&check, &RunOptions::default());
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert_eq!(
        result.outcome.reason,
        "./scripts/x.sh is in the repository but cannot be executed: no such file, or its interpreter is missing"
    );
    assert_eq!(result.outcome.exit_code, None);
}

#[cfg(unix)]
#[test]
fn relative_program_missing_is_broken() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path("sub")).unwrap();
    let mut check = check(Kind::Command, None, &["./scripts/missing.sh"]);
    check.file = "sub/jin.toml".into();
    let result = dir.run_with(&check, &RunOptions::default());
    assert_eq!(result.outcome.verdict, Verdict::Broken);
    assert_eq!(result.outcome.reason, "./scripts/missing.sh is in the repository but missing");
}

#[cfg(unix)]
#[test]
fn relative_program_shell_missing_external_tool_is_not_available() {
    let dir = TempDir::new();
    let check = check(Kind::Command, None, &["sh", "-c", "jin-no-such-tool-req114"]);
    let result = dir.run_with(&check, &RunOptions::default());
    assert_eq!(result.outcome.verdict, Verdict::NotAvailable);
    assert_eq!(result.outcome.reason, "jin-no-such-tool-req114");
}

#[cfg(unix)]
#[test]
fn relative_program_shell_missing_repository_tool_is_broken() {
    let dir = TempDir::new();
    let check = check(Kind::Command, None, &["sh", "-c", "./scripts/gone.sh"]);
    let result = dir.run_with(&check, &RunOptions::default());
    assert_eq!(result.outcome.verdict, Verdict::Broken);
    let reason = &result.outcome.reason;
    assert!(reason.starts_with("./scripts/gone.sh is in the repository but missing: "), "{reason}");
    // bash says "No such file or directory", dash "not found".
    assert!(reason.ends_with("No such file or directory") || reason.ends_with("not found"), "{reason}");
}

#[cfg(unix)]
#[test]
fn relative_program_exit_126_names_repository_program() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path("sub/scripts")).unwrap();
    script(&dir.path("sub/scripts/x.sh"), "exit 126\n", "");
    git(&dir, &["add", "-A"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "fixture"]);
    let mut check = check(Kind::Command, None, &["./scripts/x.sh"]);
    check.file = "sub/jin.toml".into();
    let result = dir.run_with(&check, &RunOptions::default());
    assert_eq!(result.outcome.verdict, Verdict::Broken);
    assert_eq!(result.outcome.reason, "./scripts/x.sh is in the repository but cannot be executed: exit 126");
    assert_eq!(result.outcome.exit_code, Some(126));
}

#[cfg(unix)]
#[test]
fn shell_exit_126_is_broken() {
    let dir = TempDir::new();
    let check = check(Kind::Command, None, &["sh", "-c", "exit 126"]);
    let result = dir.run_with(&check, &RunOptions::default());
    assert_eq!(result.outcome.verdict, Verdict::Broken);
    assert_eq!(result.outcome.reason, "exit 126: the program could not be executed");
}
