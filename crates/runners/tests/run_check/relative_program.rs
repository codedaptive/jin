use super::support::{check, script, TempDir};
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
