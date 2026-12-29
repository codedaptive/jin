use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::time::{Duration, Instant};

use super::finish_tree;
use crate::exit_outcome::exit_outcome;
use crate::{Outcome, StopCause};

#[test]
fn an_exit_first_seen_from_the_signal_on_is_told_and_leftovers_get_the_rest_of_the_grace() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let signal = at(1_000);
    for (name, observed, limit, kill_due, grace) in [
        ("before the signal", 500, Some(2_000), false, None),
        ("first seen at the signal", 1_000, Some(2_000), false, Some(2_000)),
        ("in the grace", 1_500, Some(2_000), false, Some(2_000)),
        ("in the grace with no limit", 1_500, None, false, Some(3_000)),
        ("limit at the end of the grace", 1_500, Some(3_000), false, Some(3_000)),
        ("limit passed", 2_000, Some(2_000), false, None),
        ("second stop", 1_500, None, true, None),
    ] {
        for (path, reaped) in [("process table", false), ("try_wait", true)] {
            let exit = ExitStatus::from_raw(7 << 8);
            let mut cleanup = None;
            let (status, stopped, ended, exited) = finish_tree(
                reaped.then_some(Ok(exit)), None, Some(signal), limit.map(at), at(observed), kill_due,
                |root_reaped, grace| {
                    cleanup = Some((root_reaped, grace));
                    Ok((if root_reaped { ExitStatus::from_raw(0) } else { exit }, false))
                },
            );
            assert!(!exited, "{name}, {path}");
            assert_eq!(cleanup, Some((reaped, grace.map(at))), "{name}, {path}");
            let signalled = at(observed) >= signal;
            assert_eq!(ended, signalled, "{name}, {path}");
            let status = status.unwrap();
            assert_eq!(
                exit_outcome(status.code(), status.signal(), stopped, signalled, at(observed)),
                if signalled { Outcome::Told } else { Outcome::Exited { code: 7 } },
                "{name}, {path}",
            );
        }
    }
}

#[test]
fn a_told_stop_stays_told_whatever_status_the_root_leaves() {
    let start = Instant::now();
    for (name, raw, ended_first, expected_exited) in [
        ("own exit in the grace", 3 << 8, true, true),
        ("killed child's status returned after the kill", 137 << 8, false, false),
        ("ended by TERM in the grace", 15, true, false),
        ("killed after the grace", 9, false, false),
    ] {
        let (status, stopped, _, exited) = finish_tree(
            None, Some(StopCause::Told), Some(start), None, start, false,
            |_, _| Ok((ExitStatus::from_raw(raw), ended_first)),
        );
        assert_eq!(status.unwrap(), ExitStatus::from_raw(raw), "{name}");
        assert_eq!(stopped, Some(StopCause::Told), "{name}");
        assert_eq!(exited, expected_exited, "{name}");
    }
}
