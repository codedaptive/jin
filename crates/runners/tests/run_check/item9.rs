use super::support::{assert_gone, check, TempDir};
use checks::Kind;
use procio::Outcome;
use receipts::Verdict;
use std::fs;

#[test]
fn silent_idle_tree_is_hung_and_recorded_processes_are_gone() {
    let dir = TempDir::new();
    fs::write(dir.path(".gitignore"), "pids\n").unwrap();
    let check = check(
        Kind::Command,
        None,
        &["sh", "-c", "sleep 30 & echo $$ > pids; echo $! >> pids; sleep 30"],
    );

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Hung);
    assert_eq!(result.report.unwrap().outcome, Outcome::Hung);
    let recorded = fs::read_to_string(dir.path("pids")).unwrap();
    let pids: Vec<_> = recorded.lines().collect();
    assert_eq!(pids.len(), 2);
    for pid in pids {
        assert_gone(pid);
    }
}
