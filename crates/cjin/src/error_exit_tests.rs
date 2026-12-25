// codechi:test zut
use crate::error_exit::error_exit;
use cjin_cases::ToolFault;

#[test]
fn classifies_errors_and_preserves_their_details() {
    let internal = "x\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let stopped = "ccting checkpoint was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let tagged = format!("4:{stopped}");
    let faulted = format!("4:{stopped}\ntool fault: git; slower path: the same command once git answers");
    let faulted_message = "ccting checkpoint was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.\ntool fault: git; slower path: the same command once git answers";
    let unsaved = "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p";
    let nothing_saved = format!("{stopped}\nstore not ready, results not kept: interrupted");
    let nothing_saved_message = "ccting checkpoint was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.\nstore not ready, results not kept: interrupted\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let none: &[ToolFault] = &[];
    let met: &[ToolFault] = &[ToolFault::new("git", "the same command once git answers"), ToolFault::test_file_missing()];
    let missing: &[ToolFault] = &[ToolFault::test_file_missing()];
    let lost = "4:x\nstore not ready, results not kept: r";
    let lost_message = "x\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let git_failed = "4:git rev-parse failed\ntool fault: git; slower path: the same command once git answers";
    let git_failed_message = "git rev-parse failed\ntool fault: git; slower path: the same command once git answers";
    let ting = "4:Ting not ready, nothing run: index stale\ntool fault: ting-not-ready; slower path: The same command once Ting is ready";
    let ting_message = "Ting not ready, nothing run: index stale\ntool fault: ting-not-ready; slower path: The same command once Ting is ready";
    let not_ready: &[ToolFault] = &[ToolFault::new("ting-not-ready", "The same command once Ting is ready")];
    for (error, allowed, faults, code, message) in [
        ("x", true, none, 4, internal),
        ("3:x", true, none, 4, internal),
        ("1:x", true, none, 1, "x"),
        ("1:x", false, none, 4, internal),
        ("4:x\ntool fault: git; slower path: y", false, none, 4, "x\ntool fault: git; slower path: y"),
        (&tagged, false, none, 5, "ccting checkpoint was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        (&faulted, false, none, 4, faulted_message),
        (stopped, true, none, 5, "ccting checkpoint was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        (&nothing_saved, false, none, 4, nothing_saved_message),
        (unsaved, false, none, 4, "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p"),
        (stopped, true, met, 4, stopped),
        (&faulted, false, missing, 4, faulted_message),
        (&nothing_saved, false, met, 4, nothing_saved_message),
        (lost, false, none, 4, lost_message),
        (lost, false, met, 4, lost_message),
        (git_failed, false, missing, 4, git_failed_message),
        (ting, false, not_ready, 4, ting_message),
    ] {
        assert_eq!(error_exit(error, allowed, faults), (code, message.to_owned()), "{error}, allowed={allowed}, faults={faults:?}");
    }
}
