use super::support::{assert_gone, check, TempDir};
use checks::Kind;
use procio::Outcome;
use receipts::Verdict;
use runners::{RunOptions, Watch};
use std::fs;
use std::time::Duration;

#[test]
fn silent_idle_tree_is_hung_and_recorded_processes_are_gone() {
    let dir = TempDir::new();
    fs::write(dir.path(".gitignore"), "pids\n").unwrap();
    // On Windows, PowerShell records its own id and its idle child's (a second PowerShell, started in the run's job
    // and silent), one per line, then sleeps.
    let script = "$c = Start-Process -FilePath powershell -ArgumentList '-NoProfile','-Command','Start-Sleep 30' \
        -NoNewWindow -PassThru; Set-Content -Path pids -Value $PID,$c.Id -Encoding ASCII; Start-Sleep 30";
    let words: &[&str] = if cfg!(windows) {
        &["powershell", "-NoProfile", "-Command", script]
    } else {
        &["sh", "-c", "sleep 30 & echo $$ > pids; echo $! >> pids; sleep 30"]
    };
    let check = check(Kind::Command, None, words);
    // A 2 s window, far below the script's 30 s sleeps, so the silent, idle tree is stopped by the hang watch.
    let watch = Watch {
        hang_window: Duration::from_secs(2),
        tick: Duration::from_millis(100),
        kill_grace: Duration::from_secs(1),
        alive_every: None,
        pass_through: false,
    };

    let result = dir.run_watched(&check, &RunOptions::default(), &watch);
    assert_eq!(result.outcome.verdict, Verdict::Hung, "{}", result.outcome.reason);
    assert_eq!(result.report.unwrap().outcome, Outcome::Hung);
    let recorded = fs::read_to_string(dir.path("pids")).unwrap();
    let pids: Vec<_> = recorded.lines().collect();
    assert_eq!(pids.len(), 2);
    for pid in pids {
        assert_gone(pid);
    }
}
