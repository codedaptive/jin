#![cfg(unix)]

use std::cell::Cell;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::time::{Duration, Instant};

use crate::{ScriptedWait, WaitEnd};

#[test]
fn wait_on_reports_exit_stop_deadline_and_error() {
    let zero = ExitStatus::from_raw(0);
    let three = ExitStatus::from_raw(3 << 8);
    let killed = ExitStatus::from_raw(9);
    let past = Some(Instant::now() - Duration::from_secs(1));
    let quiet = vec![(false, false)];
    let told = vec![(true, false)];
    let cases = [
        ("exits normally", vec![Ok(None), Ok(Some(zero))], quiet.clone(), None, None, Ok(WaitEnd::Exited(zero)), 0, 1, 0, vec![false]),
        ("a second stop kills at once", vec![Ok(None)], vec![(true, true)], None, None, Ok(WaitEnd::Stopped), 1, 0, 1, vec![true]),
        ("ends after the stop's TERM", vec![Ok(None), Ok(Some(zero))], told.clone(), None, None, Ok(WaitEnd::Stopped), 0, 1, 1, vec![true]),
        ("the deadline holds inside the grace", vec![Ok(None), Ok(None)], told.clone(), past, None, Ok(WaitEnd::Deadline), 1, 0, 1, vec![false]),
        ("a stop strictly before the wait's end ends it as the stop", vec![Ok(None), Ok(None)], told.clone(), past, past.map(|end| end - Duration::from_millis(1)), Ok(WaitEnd::Stopped), 1, 0, 1, vec![true]),
        ("a stop at the wait's end ends it as the bound", vec![Ok(None), Ok(None)], told.clone(), past, past, Ok(WaitEnd::Deadline), 1, 0, 1, vec![false]),
        ("a stop after the wait's end ends it as the bound", vec![Ok(None), Ok(None)], told.clone(), past, past.map(|end| end + Duration::from_millis(1)), Ok(WaitEnd::Deadline), 1, 0, 1, vec![false]),
        ("a second stop at the wait's end is the bound", vec![Ok(None)], vec![(true, true)], past, past, Ok(WaitEnd::Deadline), 1, 0, 1, vec![false]),
        ("a second stop before the wait's end is the stop", vec![Ok(None)], vec![(true, true)], past, past.map(|end| end - Duration::from_millis(1)), Ok(WaitEnd::Stopped), 1, 0, 1, vec![true]),
        ("deadline passed", vec![Ok(None), Ok(None)], quiet.clone(), past, None, Ok(WaitEnd::Deadline), 1, 0, 0, vec![false]),
        ("an exit just before the deadline kill is kept", vec![Ok(None), Ok(Some(three))], quiet.clone(), past, None, Ok(WaitEnd::Exited(three)), 0, 0, 0, vec![false]),
        ("an exit after the TERM seen at the deadline is the stop", vec![Ok(None), Ok(Some(killed))], told.clone(), past, past.map(|end| end - Duration::from_millis(1)), Ok(WaitEnd::Stopped), 0, 0, 1, vec![true]),
        ("an exit seen at the wait's end after a stop at its end is the child's", vec![Ok(None), Ok(Some(three))], told.clone(), past, past, Ok(WaitEnd::Exited(three)), 0, 0, 1, vec![false]),
        ("an exit seen at the wait's end after an earlier stop is the stop's", vec![Ok(None), Ok(Some(three))], told.clone(), past, past.map(|end| end - Duration::from_millis(1)), Ok(WaitEnd::Stopped), 0, 0, 1, vec![true]),
        ("exit precedes deadline", vec![Ok(Some(three))], quiet.clone(), past, None, Ok(WaitEnd::Exited(three)), 0, 0, 0, vec![false]),
        ("try_wait error", vec![Err(io::Error::other("scripted wait failure"))], quiet.clone(), None, None, Err("scripted wait failure"), 1, 0, 0, vec![false]),
        ("a try_wait error after the run's own limit ends as the limit", vec![Ok(None), Err(io::Error::other("scripted wait failure"))], quiet.clone(), past, None, Ok(WaitEnd::Deadline), 1, 0, 0, vec![false]),
        ("a try_wait error past the own limit at the first look ends as the limit", vec![Err(io::Error::other("scripted wait failure"))], quiet.clone(), past, None, Ok(WaitEnd::Deadline), 1, 0, 0, vec![false]),
        ("a try_wait error after a stop before the own limit is the stop", vec![Ok(None), Err(io::Error::other("scripted wait failure"))], told.clone(), past, past.map(|end| end - Duration::from_millis(1)), Ok(WaitEnd::Stopped), 1, 0, 1, vec![true]),
        ("a try_wait error after a stop after the own limit ends as the limit", vec![Ok(None), Err(io::Error::other("scripted wait failure"))], told.clone(), past, past.map(|end| end + Duration::from_millis(1)), Ok(WaitEnd::Deadline), 1, 0, 1, vec![false]),
        ("try_wait error after the stop", vec![Err(io::Error::other("scripted wait failure"))], told.clone(), None, None, Ok(WaitEnd::Stopped), 1, 0, 0, vec![true]),
        ("an exit seen before a stop is told is kept", vec![Ok(Some(three))], vec![(false, false), (false, false), (true, false)], None, None, Ok(WaitEnd::Exited(three)), 0, 0, 0, vec![false]),
        ("a stop told before the look that sees the exit is the stop", vec![Ok(Some(three))], vec![(false, false), (true, false)], None, None, Ok(WaitEnd::Stopped), 0, 0, 0, vec![true]),
        ("a failure seen after the stop", vec![Ok(Some(three))], told.clone(), None, None, Ok(WaitEnd::Stopped), 0, 0, 0, vec![true]),
        ("a signal seen after the stop", vec![Ok(Some(killed))], told.clone(), None, None, Ok(WaitEnd::Stopped), 0, 0, 0, vec![true]),
        ("a clean exit seen after the stop", vec![Ok(Some(zero))], told.clone(), None, None, Ok(WaitEnd::Stopped), 0, 0, 0, vec![true]),
    ];

    for (name, answers, signals, until, stop_at, expected, stops, looks, terms, ended) in cases {
        let mut child = ScriptedWait { answers: answers.into(), stop_at, ..Default::default() };
        let calls = Cell::new(0);
        let (actual, ends) = child.wait(until, || {
            let call = calls.get();
            calls.set(call + 1);
            signals[call.min(signals.len() - 1)]
        });
        assert_eq!(ends, ended, "{name}: ended calls");
        match (actual, expected) {
            (Ok(actual), Ok(expected)) => assert_eq!(actual, expected, "{name}"),
            (Err(actual), Err(expected)) => assert!(actual.contains(expected), "{name}: {actual}"),
            (actual, expected) => panic!("{name}: got {actual:?}, expected {expected:?}"),
        }
        assert_eq!((child.stops, child.looks, child.terms), (stops, looks, terms), "{name}");
    }
}
