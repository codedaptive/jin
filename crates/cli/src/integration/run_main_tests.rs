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
    fn checks(&self, _: &Path) -> Result<Vec<CheckReport>, SeamError> {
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
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        Ok(RunOutcome {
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
    let code = crate::run_main(&args, &FakeWorld, &home.0, Some(&home.0), None, Some("s"), 86_400, &mut out, &mut err);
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
    assert!(out.lines().last().unwrap().starts_with("next: "));
    let log = only_log_line(&home);
    assert!(log.contains("\"verb\":\"run\""));
    assert!(log.contains("\"baseline_tokens\":10000"));
    assert!(log.contains("\"time\":\"1970-01-02T00:00:00Z\""));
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
fn invalid_config_warns_once_and_keeps_default_and_exit() {
    let home = ScratchHome::new();
    home.config("savings_line = maybe\n");
    let (code, out, err) = invoke(&home, &["run"]);
    assert_eq!(code, 0);
    assert!(out.lines().next().unwrap().starts_with("[ccjin] tokens saved ≈ "));
    assert_eq!(err.lines().count(), 1);
    assert!(err.ends_with('\n'));
    assert!(err.starts_with("ccjin: ignoring ~/.config/ccjin/config.toml: "));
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

#[test]
fn moot_on_in_the_config_leaves_run_main_answer_unchanged() {
    for args in [&["run"][..], &["run", "--json"][..]] {
        let plain = ScratchHome::new();
        let baseline = invoke(&plain, args);
        let moot = ScratchHome::new();
        moot.config("moot = true\n");
        assert_eq!(invoke(&moot, args), baseline, "{args:?}");
    }
}
