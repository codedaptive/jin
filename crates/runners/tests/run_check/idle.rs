use super::support::{self, TempDir};
use checks::Kind;
use procio::Outcome;
#[cfg(unix)]
use receipts::Verdict;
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

#[cfg(unix)]
#[test]
fn a_hung_run_with_an_unreadable_log_is_broken() {
    let dir = TempDir::new();
    let log = dir.outside("output.log");
    let mut check = support::check(
        Kind::Command,
        None,
        &["sh", "-c", "rm -- \"$1\" && exec sleep 1000", "sh", log.to_str().unwrap()],
    );
    check.idle_secs = 2;
    check.limit_secs = Some(60);

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert_eq!(result.outcome.reason, "could not read the run's log: No such file or directory (os error 2)");
}

#[cfg(unix)]
#[test]
fn a_hung_run_that_printed_a_disk_line_is_broken_with_it() {
    let dir = TempDir::new();
    let mut check = support::check(
        Kind::Command,
        None,
        &["sh", "-c", "printf '   write /tmp/x: No space left on device\n'; exec sleep 1000"],
    );
    check.idle_secs = 2;
    check.limit_secs = Some(60);

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert_eq!(result.outcome.reason, "write /tmp/x: No space left on device");
}
