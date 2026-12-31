// codechi:test zut
use crate::error_exit::error_exit;
use cjin_runner::{RunFault, StopKind};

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
    let lost = "4:x\nstore not ready, results not kept: r";
    let lost_message = "x\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let git_failed = "4:git rev-parse failed\ntool fault: git; slower path: the same command once git answers";
    let git_failed_message = "git rev-parse failed\ntool fault: git; slower path: the same command once git answers";
    let ting = "4:Ting not ready, nothing run: index stale\ntool fault: ting-not-ready; slower path: The same command once Ting is ready";
    let ting_message = "Ting not ready, nothing run: index stale\ntool fault: ting-not-ready; slower path: The same command once Ting is ready";
    let bound = "py:t was stopped at the bound --within gave this invocation after 20.0 s";
    let phrase_message = "ccting checkpoint was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    let ended = |text: &str| RunFault::Stopped(StopKind::Ended, text.to_owned());
    for (error, allowed, outranked, kept, code, message) in [
        (failed("x"), true, false, None, 4, internal),
        (failed("3:x"), true, false, None, 4, internal),
        (failed("1:x"), true, false, None, 1, "x"),
        (failed("1:x"), true, false, Some(false), 1, "x"),
        (failed("1:x"), false, false, None, 4, internal),
        (failed("4:x\ntool fault: git; slower path: y"), false, false, None, 4, "x\ntool fault: git; slower path: y"),
        (ended(&tagged), false, false, None, 5, stopped),
        (ended(&faulted), false, false, Some(false), 4, faulted_message),
        (ended(stopped), true, false, None, 5, stopped),
        (ended(&nothing_saved), false, false, Some(false), 4, nothing_saved_message),
        (ended(&nothing_saved), false, false, None, 5, nothing_saved.as_str()),
        (ended(&nothing_saved), false, false, Some(true), 5, nothing_saved.as_str()),
        (ended("x"), false, false, Some(false), 4, "x\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"),
        (ended(unsaved), false, false, Some(false), 4, unsaved),
        (ended(stopped), true, true, None, 4, stopped),
        (ended(&faulted), false, true, None, 4, faulted_message),
        (ended(&nothing_saved), false, true, Some(false), 4, nothing_saved_message),
        (RunFault::Stopped(StopKind::Refused, stopped.to_owned()), false, false, None, 5, stopped),
        (RunFault::Stopped(StopKind::Bound, bound.to_owned()), false, false, None, 5, bound),
        (RunFault::Stopped(StopKind::Bound, bound.to_owned()), false, true, None, 4, bound),
        (failed("1:cargo metadata --no-deps --format-version 1 --locked failed: error: failed to parse manifest at `/repo/bad/Cargo.toml`"), true, false, None, 1, "cargo metadata --no-deps --format-version 1 --locked failed: error: failed to parse manifest at `/repo/bad/Cargo.toml`"),
        (failed("1:cargo metadata --no-deps --format-version 1 --locked failed: ccting checkpoint was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."), true, false, None, 1, "cargo metadata --no-deps --format-version 1 --locked failed: ccting checkpoint was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        (failed(stopped), false, false, None, 4, phrase_message),
        (failed(lost), false, false, Some(false), 4, lost_message),
        (failed(lost), false, true, Some(false), 4, lost_message),
        (failed(git_failed), false, true, None, 4, git_failed_message),
        (failed(ting), false, true, None, 4, ting_message),
    ] {
        assert_eq!(error_exit(&error, allowed, outranked, kept), (code, message.to_owned()),
            "{error:?}, allowed={allowed}, outranked={outranked}, kept={kept:?}");
    }
}
