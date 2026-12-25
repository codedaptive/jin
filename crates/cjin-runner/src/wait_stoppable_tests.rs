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
    terms: usize,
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

    fn term(&mut self) {
        self.terms += 1;
    }
}

#[test]
fn wait_on_reports_exit_stop_deadline_and_error() {
    let zero = ExitStatus::from_raw(0);
    let three = ExitStatus::from_raw(3 << 8);
    let killed = ExitStatus::from_raw(9);
    let past = Some(Instant::now() - Duration::from_secs(1));
    let cases = [
        ("exits normally", vec![Ok(None), Ok(Some(zero))], (false, false), None, Ok(WaitEnd::Exited(zero)), 0, 1, 0, vec![false]),
        ("a second stop kills at once", vec![Ok(None)], (true, true), None, Ok(WaitEnd::Stopped), 1, 0, 1, vec![true]),
        ("ends after the stop's TERM", vec![Ok(None), Ok(Some(zero))], (true, false), None, Ok(WaitEnd::Stopped), 0, 1, 1, vec![true]),
        ("the deadline holds inside the grace", vec![Ok(None), Ok(None)], (true, false), past, Ok(WaitEnd::Deadline), 1, 0, 1, vec![true]),
        ("deadline passed", vec![Ok(None)], (false, false), past, Ok(WaitEnd::Deadline), 1, 0, 0, vec![false]),
        ("exit precedes deadline", vec![Ok(Some(three))], (false, false), past, Ok(WaitEnd::Exited(three)), 0, 0, 0, vec![false]),
        ("try_wait error", vec![Err(io::Error::other("scripted wait failure"))], (false, false), None, Err("scripted wait failure"), 1, 0, 0, vec![false]),
        ("try_wait error after the stop", vec![Err(io::Error::other("scripted wait failure"))], (true, false), None, Ok(WaitEnd::Stopped), 1, 0, 0, vec![true]),
        ("a failure seen after the stop", vec![Ok(Some(three))], (true, false), None, Ok(WaitEnd::Stopped), 0, 0, 0, vec![true]),
        ("a signal seen after the stop", vec![Ok(Some(killed))], (true, false), None, Ok(WaitEnd::Stopped), 0, 0, 0, vec![true]),
        ("a clean exit seen after the stop", vec![Ok(Some(zero))], (true, false), None, Ok(WaitEnd::Exited(zero)), 0, 0, 0, vec![true]),
    ];

    for (name, answers, signals, until, expected, stops, looks, terms, ended) in cases {
        let mut child = ScriptedChild { answers: answers.into(), stops: 0, looks: 0, terms: 0 };
        let mut ends = Vec::new();
        let actual = wait_on(&mut child, until, || signals, |after_stop| ends.push(after_stop));
        assert_eq!(ends, ended, "{name}: ended calls");
        match (actual, expected) {
            (Ok(actual), Ok(expected)) => assert_eq!(actual, expected, "{name}"),
            (Err(actual), Err(expected)) => assert!(actual.contains(expected), "{name}: {actual}"),
            (actual, expected) => panic!("{name}: got {actual:?}, expected {expected:?}"),
        }
        assert_eq!((child.stops, child.looks, child.terms), (stops, looks, terms), "{name}");
    }
}
