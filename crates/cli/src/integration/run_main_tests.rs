use crate::args::{ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::{CheckReport, TestCounts, Verdict};
use crate::savings::RunCount;
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use receipts::Verdict as R;

struct FakeWorld;

impl Proving for FakeWorld {
    fn checks_reply(&self, _: &Path) -> Result<(Vec<CheckReport>, Vec<String>), SeamError> {
        Err(SeamError::NotAvailable { tool: "git".into() })
    }

    fn status(&self, _: &Path, _: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(SeamError::NotAvailable { tool: "git".into() })
    }

    fn proven(&self, _: &Path, _: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(SeamError::NotAvailable { tool: "git".into() })
    }

    fn show(&self, _: &Path, _: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        Ok(None)
    }
    fn run(&self, folder: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        Ok(RunOutcome {
            top: Some(folder.join("repo")),
            reports: vec![CheckReport {
                id: "unit".into(),
                kind: "test".into(),
                verdict: Verdict::Receipt(R::Proven),
                answered: true,
                receipt: Some("3fa9c2e1b07d55a0".into()),
                tests: Some(TestCounts { passed: 214, ..Default::default() }),
                ..Default::default()
            }],
            counts: vec![RunCount {
                check: "unit".into(),
                chars: 40_000,
                wall_seconds: Some(30.0),
                ran: false,
                ..Default::default()
            }],
            ..Default::default()
        })
    }
}

struct ScratchHome(PathBuf);

impl ScratchHome {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!(
            "ccjin-main-test-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn log(&self) -> PathBuf {
        self.0.join(".local/state/ccjin/savings.jsonl")
    }

    fn config(&self, text: &str) {
        let dir = self.0.join(".config/ccjin");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("config.toml"), text).unwrap();
    }

    fn seed_log(&self) {
        let log = self.log();
        fs::create_dir_all(log.parent().unwrap()).unwrap();
        fs::write(log, "existing\n").unwrap();
    }
}

impl Drop for ScratchHome {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn invoke(home: &ScratchHome, args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let moot = crate::moot::MootEnv::default();
    let code = crate::run_main_env(
        &args,
        &FakeWorld,
        &home.0,
        Some(&home.0),
        None,
        Some("s"),
        None,
        86_400,
        &moot,
        &mut out,
        &mut err,
    );
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn only_log_line(home: &ScratchHome) -> String {
    let text = fs::read_to_string(home.log()).unwrap();
    assert!(text.ends_with('\n'));
    assert_eq!(text.lines().count(), 1);
    text
}

#[test]
fn text_run_prints_savings_first_next_last_and_logs_the_run() {
    let home = ScratchHome::new();
    let (code, out, err) = invoke(&home, &["run"]);
    assert_eq!(code, 0);
    assert!(err.is_empty());
    let first = out.lines().next().unwrap();
    assert!(first.starts_with("[ccjin] tokens saved ≈ "));
    assert!(first.contains("vs the raw output of 1 run(s) ≈ 10,000 tok"));
    assert!(first.ends_with("(estimate)"), "{first}");
    assert!(out.lines().last().unwrap().starts_with("next: "));
    let log = only_log_line(&home);
    let record: serde_json::Value = serde_json::from_str(&log).unwrap();
    assert_eq!(record["top"], home.0.join("repo").display().to_string());
    assert_eq!(record["folder"], home.0.display().to_string());
    assert!(log.contains("\"verb\":\"run\""));
    assert!(log.contains("\"baseline_tokens\":10000"));
    assert!(log.contains("\"time\":\"1970-01-02T00:00:00Z\""));
}

#[test]
fn savings_line_switch_records_each_saving() {
    for (name, config, session, switch, line_on, stderr_lines) in [
        ("default", None, None, None, false, 0),
        ("variable on over ignored file", Some("savings_line = maybe\n"), Some("s"), Some("1"), true, 1),
        ("ignored file in session", Some("savings_line = maybe\n"), Some("s"), None, false, 1),
    ] {
        let home = ScratchHome::new();
        if let Some(config) = config {
            home.config(config);
        }
        let args = vec!["run".to_owned()];
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = crate::run_main_env(
            &args,
            &FakeWorld,
            &home.0,
            Some(&home.0),
            None,
            session,
            switch,
            86_400,
            &crate::moot::MootEnv::default(),
            &mut out,
            &mut err,
        );
        let out = String::from_utf8(out).unwrap();
        assert_eq!(code, 0, "{name}: {out}");
        assert_eq!(String::from_utf8(err).unwrap().lines().count(), stderr_lines, "{name}");
        assert_eq!(fs::read_to_string(home.log()).unwrap().lines().count(), 1, "{name}");
        assert_eq!(out.contains("[ccjin] tokens saved ≈ "), line_on, "{name}: {out}");
    }
}

#[test]
fn switched_off_text_savings_still_logs() {
    let home = ScratchHome::new();
    home.config("savings_line = false\n");
    let (code, out, _) = invoke(&home, &["run"]);
    assert_eq!(code, 0);
    assert!(!out.contains("[ccjin]"));
    only_log_line(&home);
}

#[test]
fn invalid_config_warns_once_and_keeps_savings_line_off() {
    let home = ScratchHome::new();
    home.config("savings_line = maybe\n");
    let (code, out, err) = invoke(&home, &["run"]);
    assert_eq!(code, 0);
    assert_eq!(err.lines().count(), 1);
    assert!(err.ends_with('\n'));
    assert!(err.starts_with("ccjin: ignoring ~/.config/ccjin/config.toml: "));
    only_log_line(&home);
    assert_eq!(fs::read_to_string(home.0.join(".local/state/ccjin/runs.jsonl")).unwrap().lines().count(), 1);
    assert!(!out.contains("[ccjin] tokens saved"), "{out}");
}

#[test]
fn json_run_contains_savings_and_logs_without_text_line() {
    let home = ScratchHome::new();
    let (code, out, err) = invoke(&home, &["run", "--json"]);
    assert_eq!(code, 0);
    assert!(err.is_empty());
    assert!(!out.contains("[ccjin]"));
    assert_eq!(out.lines().count(), 1);
    assert!(out.starts_with('{'));
    assert!(out.ends_with("}\n"));
    assert!(out.contains("\"saved\":{"));
    assert!(out.contains("\"baseline_tokens\":10000"));
    assert!(out.contains("\"exit\":0"));
    only_log_line(&home);
}

#[test]
fn usage_error_has_next_step_and_does_not_append() {
    let home = ScratchHome::new();
    home.seed_log();
    let (code, out, _) = invoke(&home, &["run", "--reach", "main"]);
    assert_eq!(code, 2);
    assert!(out.lines().last().unwrap().starts_with("next: "));
    assert_eq!(fs::read_to_string(home.log()).unwrap(), "existing\n");
}

#[test]
fn unavailable_status_has_next_step_and_does_not_append() {
    let home = ScratchHome::new();
    home.seed_log();
    let (code, out, _) = invoke(&home, &["status"]);
    assert_eq!(code, 3);
    assert!(out.lines().last().unwrap().starts_with("next: "));
    assert_eq!(fs::read_to_string(home.log()).unwrap(), "existing\n");
}

