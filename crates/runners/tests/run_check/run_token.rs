use super::support::{check, git, require_tool, script, shell, TempDir};
use checks::{Check, Kind};
use receipts::Verdict;
use runners::{reproduce::reproduce_measure_and_versions_in, Watch};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn token_check(dir: &TempDir, unix_end: &str, windows_end: &str) -> Check {
    script(
        &dir.path("token-check"),
        &format!("IFS= read -r l < \"$CCJIN_RUN_TOKEN\" && [ \"$l\" = \"ccjin run token 1\" ] || exit 1\nprintf '%s\\n' \"$CCJIN_RUN_TOKEN\" > \"$TOKEN_CAPTURE\"\n{unix_end}\n"),
        &format!("if not defined CCJIN_RUN_TOKEN exit /b 1\r\nset /p L=<\"%CCJIN_RUN_TOKEN%\"\r\nif not \"%L%\"==\"ccjin run token 1\" exit /b 1\r\n>\"%TOKEN_CAPTURE%\" echo %CCJIN_RUN_TOKEN%\r\n{windows_end}\r\n"),
    );
    let mut check = check(Kind::Command, None, &shell("sh token-check", "cmd /C token-check.cmd"));
    check.env.insert("TOKEN_CAPTURE".into(), dir.outside("token-path").to_string_lossy().into_owned());
    check
}

fn captured_token(dir: &TempDir) -> PathBuf {
    assert!(dir.outside("token-path").is_file(), "command did not observe a valid token");
    let token = PathBuf::from(fs::read_to_string(dir.outside("token-path")).unwrap().trim());
    assert!(token.is_absolute(), "{}", token.display());
    let name = token.file_name().unwrap().to_str().unwrap();
    let prefix = format!("{}-run-token-", std::process::id());
    let digits = name.strip_prefix(&prefix).unwrap();
    assert_eq!(digits.len(), 32, "{name}");
    assert!(digits.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "{name}");
    assert!(!token.exists(), "{}", token.display());
    token
}

fn run_case(bogus_env: bool, existing_tmp: bool, unix_end: &str, windows_end: &str, expected: Verdict, limit: Option<u64>) {
    let dir = TempDir::new();
    if existing_tmp {
        fs::create_dir_all(dir.path(".jin/tmp")).unwrap();
    }
    let mut check = token_check(&dir, unix_end, windows_end);
    if bogus_env {
        check.env.insert("CCJIN_RUN_TOKEN".into(), "bogus".into());
    }
    if let Some(seconds) = limit {
        check.limit_secs = Some(seconds);
    }
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, expected, "{}", result.outcome.reason);
    let token = captured_token(&dir);
    assert_eq!(token.parent().unwrap(), dir.path(".jin/tmp"));
    if existing_tmp {
        assert!(dir.path(".jin/tmp").is_dir());
        assert!(fs::read_dir(dir.path(".jin/tmp")).unwrap().all(|entry|
            !entry.unwrap().file_name().to_string_lossy().contains("-run-token-")));
    } else {
        assert!(!dir.path(".jin").exists());
    }
}

macro_rules! run_rows {
    ($($name:ident: ($bogus:expr, $existing:expr, $unix:expr, $windows:expr, $verdict:expr, $limit:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            run_case($bogus, $existing, $unix, $windows, $verdict, $limit);
        })+
    };
}

run_rows! {
    run_check_valid_token: (false, false, "exit 0", "exit /b 0", Verdict::Proven, None),
    run_check_overrides_check_env: (true, false, "exit 0", "exit /b 0", Verdict::Proven, None),
    run_check_failed: (false, false, "exit 1", "exit /b 1", Verdict::Failed, None),
    run_check_time_limit: (false, false, "sleep 30", "ping -n 30 127.0.0.1 >nul", Verdict::Hung, Some(1)),
    run_check_existing_tmp: (false, true, "exit 0", "exit /b 0", Verdict::Proven, None),
}

#[test]
fn run_check_flaky_rerun_shares_token() {
    require_tool("pytest");
    let dir = TempDir::new();
    fs::write(dir.path("test_token.py"), r#"import os
from pathlib import Path

def test_token():
    token = Path(os.environ['CCJIN_RUN_TOKEN'])
    assert token.is_absolute()
    assert token.read_text().splitlines()[0] == 'ccjin run token 1'
    capture = Path(os.environ['TOKEN_CAPTURE'])
    if not capture.exists():
        capture.write_text(str(token))
        assert False, 'first run'
    assert capture.read_text() == str(token)
"#).unwrap();
    let mut check = check(Kind::Test, Some("pytest"), &["pytest", "-v", "-p", "no:cacheprovider"]);
    check.env.insert("PYTHONDONTWRITEBYTECODE".into(), "1".into());
    check.env.insert("TOKEN_CAPTURE".into(), dir.outside("token-path").to_string_lossy().into_owned());
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Flaky, "{}", result.outcome.reason);
    assert_eq!(captured_token(&dir).parent().unwrap(), dir.path(".jin/tmp"));
    assert!(!dir.path(".jin").exists());
}

fn no_tokens_under(path: &Path) {
    for entry in fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        assert!(!entry.file_name().to_string_lossy().contains("-run-token-"));
        if entry.file_type().unwrap().is_dir() {
            no_tokens_under(&entry.path());
        }
    }
}

#[test]
fn reproduce_measure_and_versions_in_uses_scratch_token() {
    let dir = TempDir::new();
    let check = token_check(&dir, "exit 0", "exit /b 0");
    git(&dir, &["add", "-A"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "fixture"]);
    let output = Command::new("git").args(["rev-parse", "HEAD"]).current_dir(dir.path("")).output().unwrap();
    assert!(output.status.success());
    let revision = String::from_utf8(output.stdout).unwrap();
    let (result, _) = reproduce_measure_and_versions_in(
        &check, &[], &dir.path(""), revision.trim(), &dir.outside("output.log"), &dir.outside("scratch"),
        &Watch::default(), &dir.outside("cargo-home"),
    );
    assert_eq!(result.run.outcome.verdict, Verdict::Proven, "{}", result.run.outcome.reason);
    assert!(captured_token(&dir).starts_with(dir.outside("scratch")));
    assert!(!dir.path(".jin").exists());
    no_tokens_under(&dir.outside("scratch"));
}

#[cfg(target_os = "macos")]
#[test]
fn learn_check_with_token_uses_token() {
    let dir = TempDir::new();
    let check = token_check(&dir, "exit 0", "exit /b 0");
    let token = runners::RunToken::make(&runners::run_token_folder(&dir.path(""))).unwrap();
    let result = runners::learn_check_with_token(&check, &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"), &Watch::default(), &token);
    drop(token);
    assert_eq!(result.run.outcome.verdict, Verdict::Proven, "{}", result.run.outcome.reason);
    assert_eq!(captured_token(&dir).parent().unwrap(), dir.path(".jin/tmp"));
    assert!(!dir.path(".jin").exists());
}

#[test]
fn run_token_make_names_file_and_why() {
    let dir = TempDir::new();
    fs::write(dir.path("blocker"), "not a folder").unwrap();
    let folder = dir.path("blocker").join("tmp");
    let reason = runners::RunToken::make(&folder).expect_err("token creation should fail");
    let prefix = format!(
        "could not make the run token {}-run-token-",
        folder.join(std::process::id().to_string()).display()
    );
    let rest = reason.strip_prefix(&prefix).expect("reason must name the token path and pid");
    assert!(rest.len() >= 32, "reason has a short token name: {reason}");
    let (digits, rest) = rest.split_at(32);
    assert!(digits.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "{reason}");
    let why = rest.strip_prefix(": ").expect("reason must separate the path from the error");
    assert!(!why.is_empty(), "reason must say why token creation failed");
}

#[test]
fn run_check_cannot_make_token() {
    let dir = TempDir::new();
    fs::create_dir(dir.path(".jin")).unwrap();
    fs::write(dir.path(".jin/tmp"), "not a folder").unwrap();
    let mut check = check(Kind::Command, None, &shell("printf started > \"$MARKER\"", "echo started>\"%MARKER%\""));
    check.env.insert("MARKER".into(), dir.outside("marker").to_string_lossy().into_owned());
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert!(result.report.is_none());
    assert!(result.outcome.reason.contains("run-token-"), "{}", result.outcome.reason);
    assert!(result.outcome.reason.contains(dir.path(".jin").to_str().unwrap()), "{}", result.outcome.reason);
    assert!(!dir.outside("marker").exists());
}
