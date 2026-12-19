#![cfg(unix)]

use std::collections::VecDeque;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::time::{Duration, Instant};

use super::{wait_on, Waitable};
use crate::WaitEnd;

struct ScriptedChild {
    answers: VecDeque<io::Result<Option<ExitStatus>>>,
    stops: usize,
    looks: usize,
}

impl Waitable for ScriptedChild {
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.answers.pop_front().expect("unexpected try_wait")
    }

    fn look(&mut self) {
        self.looks += 1;
    }

    fn stop_tree(&mut self) {
        self.stops += 1;
    }
}

#[test]
fn wait_on_reports_exit_stop_deadline_and_error() {
    let zero = ExitStatus::from_raw(0);
    let three = ExitStatus::from_raw(3 << 8);
    let cases = [
        (
            "exits normally",
            vec![Ok(None), Ok(Some(zero))],
            false,
            None,
            Ok(WaitEnd::Exited(zero)),
            0,
            1,
        ),
        (
            "exit precedes stop",
            vec![Ok(Some(three))],
            true,
            None,
            Ok(WaitEnd::Exited(three)),
            0,
            0,
        ),
        (
            "stop requested",
            vec![Ok(None)],
            true,
            None,
            Ok(WaitEnd::Stopped),
            1,
            0,
        ),
        (
            "deadline passed",
            vec![Ok(None)],
            false,
            Some(Instant::now() - Duration::from_secs(1)),
            Ok(WaitEnd::Deadline),
            1,
            0,
        ),
        (
            "exit precedes deadline",
            vec![Ok(Some(three))],
            false,
            Some(Instant::now() - Duration::from_secs(1)),
            Ok(WaitEnd::Exited(three)),
            0,
            0,
        ),
        (
            "try_wait error",
            vec![Err(io::Error::other("scripted wait failure"))],
            false,
            None,
            Err("scripted wait failure"),
            1,
            0,
        ),
    ];

    for (name, answers, stopped, until, expected, stops, looks) in cases {
        let mut child = ScriptedChild {
            answers: answers.into(),
            stops: 0,
            looks: 0,
        };
        let actual = wait_on(&mut child, until, || stopped);
        match (actual, expected) {
            (Ok(actual), Ok(expected)) => assert_eq!(actual, expected, "{name}"),
            (Err(actual), Err(expected)) => assert!(actual.contains(expected), "{name}: {actual}"),
            (actual, expected) => panic!("{name}: got {actual:?}, expected {expected:?}"),
        }
        assert_eq!(child.stops, stops, "{name}");
        assert_eq!(child.looks, looks, "{name}");
    }
}
