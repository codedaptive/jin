// codechi:test zut
use crate::answered::answered;
use crate::unwritten::Unwritten::{Blocked, Closed, Failed, Stopped};
use std::io::Error;

#[test]
fn exit_and_stderr() {
    let blocked = [
        "cjin: the answer was not read within 60 s; Jin stopped writing it.",
        "tool fault: output-blocked; slower path: the same command, with its standard output read as it comes or sent to a file; the saved results answer it without running the tests again",
    ];
    let failed = [
        "cjin: stdout: denied",
        "tool fault: internal; slower path: the tests run by their own tool, without Jin",
    ];
    for (result, exit, expected, lines) in [
        (Ok(()), 3, 3, &[][..]),
        (Err(Closed), 0, 0, &[]),
        (Err(Closed), 3, 3, &[]),
        (Err(Stopped), 0, 5, &[]),
        (Err(Stopped), 3, 5, &[]),
        (Err(Stopped), 1, 1, &[]),
        (Err(Stopped), 4, 4, &[]),
        (Err(Blocked), 0, 4, &blocked),
        (Err(Blocked), 1, 1, &blocked),
        (Err(Failed(Error::other("denied"))), 0, 4, &failed),
        (Err(Failed(Error::other("denied"))), 1, 1, &failed),
    ] {
        let case = format!("{result:?} with exit {exit}");
        let (code, stderr) = answered(result, exit);
        assert_eq!(code, expected, "{case}");
        assert_eq!(stderr, lines, "{case}");
    }
}
