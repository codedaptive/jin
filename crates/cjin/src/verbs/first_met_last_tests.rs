// codechi:test zut
use super::first_met_last::first_met_last;
use cjin_cases::ToolFault;

#[test]
fn names_each_fault_once_the_first_met_last() {
    let stopped = "ccting checkpoint was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let git = "tool fault: git; slower path: the same command once git answers";
    let missing = "tool fault: test-file-missing; slower path: The same command: the next listing drops a deleted file; if it repeats, report it";
    let store = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let ting = "Ting not ready, nothing run: index stale\ntool fault: ting-not-ready; slower path: The same command once Ting is ready";
    let ting_fault = "tool fault: ting-not-ready; slower path: The same command once Ting is ready";
    let met = [ToolFault::new("git", "the same command once git answers"), ToolFault::test_file_missing()];
    let file_missing = [ToolFault::test_file_missing()];
    let not_ready = [ToolFault::new("ting-not-ready", "The same command once Ting is ready")];
    let missing_not_ready = [ToolFault::test_file_missing(), ToolFault::new("ting-not-ready", "The same command once Ting is ready")];
    for (row, message, faults, expected) in [
        ("no fault met", "x".to_owned(), &[][..], vec!["x"]),
        ("empty message, git met first", String::new(), &met[..], vec![missing, git]),
        ("a told stop, git met first", stopped.to_owned(), &met[..], vec![stopped, missing, git]),
        ("the message holds git", format!("{stopped}\n{git}"), &file_missing[..], vec![stopped, git, missing]),
        ("a failed save, git met first", format!("x\nstore not ready, results not kept: r\n{store}"), &met[..],
            vec!["x", "store not ready, results not kept: r", store, missing, git]),
        ("the message holds the only fault", ting.to_owned(), &not_ready[..], vec!["Ting not ready, nothing run: index stale", ting_fault]),
        ("the message holds the later fault", ting.to_owned(), &missing_not_ready[..],
            vec!["Ting not ready, nothing run: index stale", ting_fault, missing]),
    ] {
        assert_eq!(first_met_last(message, faults).lines().collect::<Vec<_>>(), expected, "{row}");
    }
}
