// codechi:test zut
use crate::call_end::call_end;
use cjin_runner::WaitEnd;
use cjin_ting::{NotReady, NotYetWhy, StopKind, TingError};
use std::process::ExitStatus;

#[test]
fn call_end_keeps_the_observed_end_whatever_the_moment() {
    let stopped = TingError::Stopped(StopKind::Told, "told".into());
    let success = ExitStatus::default();
    #[cfg(unix)]
    let failure = {
        use std::os::unix::process::ExitStatusExt;
        ExitStatus::from_raw(256)
    };
    let mut failures = Vec::new();
    for (limit, at_end) in [
        (
            "bound cut",
            TingError::NotReady(NotReady::Stopped(StopKind::Bound, "the call's --within bound passed; the same command asks again".into(), None)),
        ),
        ("question timeout", TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Silent(3) }),
    ] {
        let cases = [
            ("successful exit, whatever the moment: the exit is kept", Ok(WaitEnd::Exited(success)), Ok(success)),
            #[cfg(unix)]
            ("failed exit, whatever the moment: the exit is kept", Ok(WaitEnd::Exited(failure)), Ok(failure)),
            ("stop: the stop is kept", Ok(WaitEnd::Stopped), Err(stopped.clone())),
            ("deadline: the limit's answer", Ok(WaitEnd::Deadline), Err(at_end.clone())),
            (
                "try_wait error, whatever the moment: the Ting failure, not the limit's answer",
                Err("No child processes (os error 10)".into()),
                Err(TingError::Other("No child processes (os error 10)".into())),
            ),
        ];
        for (name, end, expected) in cases {
            let actual = call_end(end, stopped.clone(), at_end.clone());
            if actual != expected {
                failures.push(format!("{limit}: {name}: expected {expected:?}, got {actual:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
