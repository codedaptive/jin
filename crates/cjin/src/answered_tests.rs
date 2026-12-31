// codechi:test zut
use crate::answered::answered;
use crate::unwritten::Unwritten::{Blocked, Closed, Failed, Stopped};
use std::io::Error;

#[test]
fn exit_and_stderr() {
    let blocked = [
        "the answer was not read within 60 s; Jin stopped writing it.",
        "cjin: tool fault: output-blocked; slower path: the same command, with its standard output read as it comes or sent to a file; the saved results answer it without running the tests again",
    ];
    let blocked_held = [
        "held",
        "the answer was not read within 60 s; Jin stopped writing it.",
        "cjin: tool fault: output-blocked; slower path: the same command, with its standard output read as it comes or sent to a file; the saved results answer it without running the tests again",
    ];
    let failed = [
        "stdout: denied",
        "cjin: tool fault: internal; slower path: the tests run by their own tool, without Jin",
    ];
    let failed_held = [
        "held",
        "stdout: denied",
        "cjin: tool fault: internal; slower path: the tests run by their own tool, without Jin",
    ];
    for (result, exit, held, may_call, expected, lines) in [
        (Ok(()), 3, None, false, 3, &[][..]),
        (Err(Closed), 0, None, false, 0, &[]),
        (Err(Closed), 3, None, false, 3, &[]),
        (Err(Stopped), 0, None, false, 5, &[]),
        (Err(Stopped), 3, None, false, 5, &[]),
        (Err(Stopped), 1, None, false, 1, &[]),
        (Err(Stopped), 4, None, false, 4, &[]),
        (Err(Blocked), 0, None, true, 4, &blocked),
        (Err(Blocked), 1, Some("held"), true, 1, &blocked_held),
        (Err(Failed(Error::other("denied"))), 0, None, true, 4, &failed),
        (Err(Failed(Error::other("denied"))), 1, Some("held"), true, 1, &failed_held),
    ] {
        let case = format!("{result:?} with exit {exit} held={held:?}");
        let (code, stderr) = answered(result, exit, || {
            assert!(may_call, "held called for {case}");
            held.map(str::to_owned)
        });
        assert_eq!(code, expected, "{case}");
        assert_eq!(stderr, lines, "{case}");
    }
}
