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
    let strict: fn(Instant, Instant) -> bool = procio::stop_before;
    let wins: fn(Instant, Instant) -> bool = procio::stop_by;
    let cases = [
        ("exits normally", strict, vec![Ok(None), Ok(Some(zero))], quiet.clone(), None, None, None, Ok(WaitEnd::Exited(zero)), 0, 1, 0, 1, vec![false]),
        ("a second stop kills at once without TERM", strict, vec![Ok(None)], vec![(true, true)], None, None, None, Ok(WaitEnd::Stopped), 1, 0, 0, 0, vec![true]),
        ("ends after the stop's TERM", strict, vec![Ok(None), Ok(Some(zero))], told.clone(), None, None, None, Ok(WaitEnd::Stopped), 0, 1, 1, 1, vec![true]),
        ("the deadline holds inside the grace", strict, vec![Ok(None), Ok(None)], told.clone(), past, None, None, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
        ("a stop strictly before the wait's end ends it as the stop", strict, vec![Ok(None), Ok(None)], told.clone(), past, past.map(|end| end - Duration::from_millis(1)), None, Ok(WaitEnd::Stopped), 1, 0, 0, 0, vec![true]),
        ("a stop at the wait's end ends it as the bound", strict, vec![Ok(None), Ok(None)], told.clone(), past, past, None, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
        ("a stop after the wait's end ends it as the bound", strict, vec![Ok(None), Ok(None)], told.clone(), past, past.map(|end| end + Duration::from_millis(1)), None, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
        ("a second stop at the wait's end is the bound", strict, vec![Ok(None)], vec![(true, true)], past, past, None, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
        ("a second stop before the wait's end is the stop", strict, vec![Ok(None)], vec![(true, true)], past, past.map(|end| end - Duration::from_millis(1)), None, Ok(WaitEnd::Stopped), 1, 0, 0, 0, vec![true]),
        ("deadline passed", strict, vec![Ok(None), Ok(None)], quiet.clone(), past, None, None, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
        ("bound alone kills without TERM", strict, vec![Ok(None), Ok(None)], quiet.clone(), None, None, past, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
        ("bound cuts the stop grace before the own limit", wins, vec![Ok(None), Ok(None)], told.clone(), Some(Instant::now() + Duration::from_secs(60)), past.map(|end| end - Duration::from_millis(1)), past, Ok(WaitEnd::Stopped), 1, 0, 0, 0, vec![true]),
        ("an exit first seen past the own limit is the limit's", strict, vec![Ok(None), Ok(Some(three))], quiet.clone(), past, None, None, Ok(WaitEnd::Deadline), 0, 0, 0, 1, vec![false]),
        ("a clean exit first seen past the own limit is the limit's", strict, vec![Ok(Some(zero))], quiet.clone(), past, None, None, Ok(WaitEnd::Deadline), 0, 0, 0, 1, vec![false]),
        ("a signal first seen past the own limit is the limit's", strict, vec![Ok(Some(killed))], quiet.clone(), past, None, None, Ok(WaitEnd::Deadline), 0, 0, 0, 1, vec![false]),
        ("a signal exit seen at the deadline after an earlier stop is the stop's", strict, vec![Ok(None), Ok(Some(killed))], told.clone(), past, past.map(|end| end - Duration::from_millis(1)), None, Ok(WaitEnd::Stopped), 0, 0, 0, 1, vec![true]),
        ("an exit seen at the wait's end after a stop at its end is the limit's", strict, vec![Ok(None), Ok(Some(three))], told.clone(), past, past, None, Ok(WaitEnd::Deadline), 0, 0, 0, 1, vec![false]),
        ("an exit seen at the wait's end after an earlier stop is the stop's", strict, vec![Ok(None), Ok(Some(three))], told.clone(), past, past.map(|end| end - Duration::from_millis(1)), None, Ok(WaitEnd::Stopped), 0, 0, 0, 1, vec![true]),
        ("an exit at the first look past the own limit is the limit's", strict, vec![Ok(Some(three))], quiet.clone(), past, None, None, Ok(WaitEnd::Deadline), 0, 0, 0, 1, vec![false]),
        ("an exit seen after the bound keeps its own answer", strict, vec![Ok(Some(three))], quiet.clone(), past, None, past, Ok(WaitEnd::Exited(three)), 0, 0, 0, 1, vec![false]),
        ("an exit seen after the own limit before a later bound is the limit's", strict, vec![Ok(Some(three))], quiet.clone(), past, None, past.map(|end| end + Duration::from_millis(1)), Ok(WaitEnd::Deadline), 0, 0, 0, 1, vec![false]),
        ("try_wait error", strict, vec![Err(io::Error::other("scripted wait failure"))], quiet.clone(), None, None, None, Err("scripted wait failure"), 1, 0, 0, 0, vec![false]),
        ("a try_wait error after the run's own limit ends as the limit", strict, vec![Ok(None), Err(io::Error::other("scripted wait failure"))], quiet.clone(), past, None, None, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
        ("a try_wait error past the own limit at the first look ends as the limit", strict, vec![Err(io::Error::other("scripted wait failure"))], quiet.clone(), past, None, None, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
        ("a try_wait error after a stop before the own limit is the stop", strict, vec![Ok(None), Err(io::Error::other("scripted wait failure"))], told.clone(), past, past.map(|end| end - Duration::from_millis(1)), None, Ok(WaitEnd::Stopped), 1, 0, 0, 0, vec![true]),
        ("a try_wait error after a stop after the own limit ends as the limit", strict, vec![Ok(None), Err(io::Error::other("scripted wait failure"))], told.clone(), past, past.map(|end| end + Duration::from_millis(1)), None, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
        ("try_wait error after the stop", strict, vec![Err(io::Error::other("scripted wait failure"))], told.clone(), None, None, None, Ok(WaitEnd::Stopped), 1, 0, 0, 0, vec![true]),
        ("an exit seen before a stop is told is kept", strict, vec![Ok(Some(three))], vec![(false, false), (false, false), (true, false)], None, None, None, Ok(WaitEnd::Exited(three)), 0, 0, 0, 1, vec![false]),
        ("a stop told before the look that sees the exit is the stop", strict, vec![Ok(Some(three))], vec![(false, false), (true, false)], None, None, None, Ok(WaitEnd::Stopped), 0, 0, 0, 1, vec![true]),
        ("a failure seen after the stop", strict, vec![Ok(Some(three))], told.clone(), None, None, None, Ok(WaitEnd::Stopped), 0, 0, 0, 1, vec![true]),
        ("a signal seen after the stop", strict, vec![Ok(Some(killed))], told.clone(), None, None, None, Ok(WaitEnd::Stopped), 0, 0, 0, 1, vec![true]),
        ("a clean exit seen after the stop", strict, vec![Ok(Some(zero))], told.clone(), None, None, None, Ok(WaitEnd::Stopped), 0, 0, 0, 1, vec![true]),
        ("with the stop-wins tie a stop at the own limit is the stop", wins, vec![Ok(None), Ok(None)], told.clone(), past, past, None, Ok(WaitEnd::Stopped), 1, 0, 0, 0, vec![true]),
        ("with the stop-wins tie a second stop at the own limit is the stop", wins, vec![Ok(None)], vec![(true, true)], past, past, None, Ok(WaitEnd::Stopped), 1, 0, 0, 0, vec![true]),
        ("with the stop-wins tie an exit after a stop at the own limit is the stop", wins, vec![Ok(None), Ok(Some(three))], told.clone(), past, past, None, Ok(WaitEnd::Stopped), 0, 0, 0, 1, vec![true]),
        ("with the stop-wins tie a stop at the own limit and the bound at one moment is the deadline", wins, vec![Ok(None), Ok(None)], told.clone(), past, past, past, Ok(WaitEnd::Deadline), 1, 0, 0, 0, vec![false]),
    ];

    for (name, tie, answers, signals, until, stop_at, bound, expected, stops, looks, terms, ends, ended) in cases {
        let mut child = ScriptedWait { answers: answers.into(), stop_at, bound, tie: Some(tie), ..Default::default() };
        let calls = Cell::new(0);
        let (actual, ended_calls) = child.wait(until, || {
            let call = calls.get();
            calls.set(call + 1);
            signals[call.min(signals.len() - 1)]
        });
        assert_eq!(ended_calls, ended, "{name}: ended calls");
        match (actual, expected) {
            (Ok(actual), Ok(expected)) => assert_eq!(actual, expected, "{name}"),
            (Err(actual), Err(expected)) => assert!(actual.contains(expected), "{name}: {actual}"),
            (actual, expected) => panic!("{name}: got {actual:?}, expected {expected:?}"),
        }
        assert_eq!((child.stops, child.looks, child.terms, child.ends), (stops, looks, terms, ends), "{name}");
    }
}

#[test]
fn unowned_descendants_are_left_running_only_on_natural_exit() {
    for status in [ExitStatus::from_raw(0), ExitStatus::from_raw(3 << 8)] {
        for (requested, expected, ends) in [(false, WaitEnd::Exited(status), 0), (true, WaitEnd::Stopped, 1)] {
            let mut child = ScriptedWait { answers: [Ok(Some(status))].into(), ..Default::default() };
            let end = super::wait_on(
                &mut child, (None, None), procio::stop_before, false,
                || (requested, false), || None, |stopped| assert_eq!(stopped, requested),
            );
            assert_eq!(end, Ok(expected), "{status}, requested={requested}");
            assert_eq!((child.stops, child.terms, child.ends), (0, 0, ends), "{status}, requested={requested}");
        }
    }
}

#[test]
fn a_build_exit_seen_past_the_bound_is_cut_without_signalling_the_root() {
    let limit = Instant::now();
    let bound = Some(limit - Duration::from_secs(1));
    let cmd = crate::cmd("build", &[], std::path::Path::new("."), &[]);
    for status in [ExitStatus::from_raw(0), ExitStatus::from_raw(3 << 8)] {
        let mut child = ScriptedWait { answers: [Ok(Some(status))].into(), bound, ..Default::default() };
        let (end, cut, fault, _) = crate::judged_wait(crate::Judge::Build, bound, &cmd, || {
            child.wait(Some(limit), || (false, false)).0
        }).unwrap();
        assert_eq!((end, cut, fault), (WaitEnd::Deadline, true, None), "{status}");
        assert_eq!((child.terms, child.stops), (0, 0), "{status}");
    }
}
