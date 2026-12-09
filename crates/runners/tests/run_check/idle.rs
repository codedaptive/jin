use super::support::{self, TempDir};
use checks::Kind;
use procio::Outcome;
use runners::RunOptions;

#[test]
fn a_silent_idle_run_is_hung_after_the_checks_idle_secs() {
    let dir = TempDir::new();
    let words: &[&str] = if cfg!(windows) {
        &["powershell", "-NoProfile", "-Command", "Start-Sleep 1000"]
    } else {
        &["sh", "-c", "sleep 1000"]
    };
    let mut check = support::check(Kind::Command, None, words);
    // The 2 s idle window is far below the 60 s limit and 1000 s sleep, so the check's idle, not the limit, ends it
    // as hung.
    check.idle_secs = 2;
    check.limit_secs = Some(60);

    let result = dir.run_with(&check, &RunOptions::default());
    assert_eq!(result.report.as_ref().unwrap().outcome, Outcome::Hung, "{}", result.outcome.reason);
}
