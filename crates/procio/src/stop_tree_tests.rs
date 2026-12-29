use std::cell::Cell;
use std::time::{Duration, Instant};

use super::{ended_before_kill, signal_tree};
use crate::grace_end::grace_end;
use crate::hang_watch::HangWatch;
use crate::signal::Signal::{Kill, Term};
use crate::StopCause::{Hung, OverLimit, Told};
use crate::{Cmd, RunSpec, StopCause};

#[test]
fn signal_tree_follows_the_first_cause_and_the_earliest_kill_time() {
    let start = Instant::now();
    let sec = Duration::from_secs;
    let onset = sec(3);
    let immediate = &[(sec(3), Kill, vec![11])][..];
    let full = &[(sec(3), Term, vec![11]), (sec(5), Kill, vec![11, 22])][..];
    let cut = &[(sec(3), Term, vec![11]), (sec(4), Kill, vec![11, 22])][..];
    let descendant_full = &[(sec(3), Term, vec![11, 22]), (sec(5), Kill, vec![11, 22])][..];
    let descendant_cut = &[(sec(3), Term, vec![11, 22]), (sec(4), Kill, vec![11, 22])][..];
    for (name, limit, window, signal, root_ended, second, expected_cause, events) in [
        ("told", None, 10, Some(3), false, None, Some(Told), full),
        ("descendant survives root term", None, 10, Some(3), false, None, Some(Told), descendant_full),
        ("descendant survives root term until limit", Some(4), 10, Some(3), false, None, Some(Told), descendant_cut),
        ("limit during grace", Some(4), 10, Some(3), false, None, Some(Told), cut),
        ("limit at the end of the grace", Some(5), 10, Some(3), false, None, Some(Told), full),
        ("second stop", None, 10, Some(3), false, Some(4), Some(Told), cut),
        ("plain limit", Some(3), 10, None, false, None, Some(OverLimit), immediate),
        ("hung", None, 3, None, false, None, Some(Hung), immediate),
        ("natural exit", None, 10, None, true, None, None, immediate),
        ("root ended before the signal", None, 10, Some(4), true, None, None, immediate),
        ("root ended, first seen at the signal", None, 10, Some(3), true, None, None, full),
        ("root ended in the grace", None, 10, Some(2), true, None, None, cut),
        ("root ended, limit during grace", Some(4), 10, Some(3), true, None, None, cut),
        ("root ended, limit passed", Some(3), 10, Some(2), true, None, None, immediate),
        ("root ended, second stop", None, 10, Some(3), true, Some(4), None, cut),
    ] {
        let spec = RunSpec {
            limit: limit.map(sec),
            hang_window: sec(window),
            ..RunSpec::new(Cmd::new("p"), "log".into())
        };
        let mut watch = HangWatch::new(spec.hang_window);
        watch.observe(sec(0)..sec(0), 0, Some(sec(0)));
        let (cause, due) = if root_ended {
            (None, false)
        } else {
            StopCause::now(&spec, &mut watch, onset..onset, 0, Some(sec(0)), signal.map(sec), false)
        };
        let now = Cell::new(start + onset);
        let stop_at = signal.map(|at| start + sec(at));
        let grace = grace_end(cause, stop_at, spec.limit.map(|d| start + d), now.get(), due);
        let mut sent = Vec::new();
        let root_exits_on_term = name.starts_with("descendant survives root term");
        let termed = Cell::new(false);
        signal_tree(
            if root_exits_on_term { vec![11, 22] } else { vec![11] },
            grace,
            || if root_exits_on_term && termed.get() || now.get() > start + onset { vec![22] } else { vec![11] },
            |pids, signal| {
                termed.set(signal == Term);
                sent.push((now.get() - start, signal, pids.to_vec()));
            },
            |pids| !root_exits_on_term || pids.contains(&22),
            || (now.get(), second.is_some_and(|at| now.get() >= start + sec(at))),
            |deadline| {
                assert!(now.get() < deadline, "{name}");
                now.set(second.map_or(deadline, |at| deadline.min(start + sec(at))));
            },
        );
        assert_eq!(cause, expected_cause, "{name}");
        assert_eq!(sent, events, "{name}");
    }
}

#[test]
fn a_snapshot_ending_the_grace_only_adds_kill_targets() {
    for (name, second_stop) in [("deadline crossed", false), ("second stop", true)] {
        let now = Cell::new(Instant::now());
        let kill = Cell::new(false);
        let deadline = now.get() + Duration::from_secs(2);
        let mut sent = Vec::new();
        signal_tree(
            vec![11],
            Some(deadline),
            || {
                if second_stop {
                    kill.set(true);
                } else {
                    now.set(deadline);
                }
                vec![22]
            },
            |pids, signal| sent.push((signal, pids.to_vec())),
            |_| true,
            || (now.get(), kill.get()),
            |_| panic!("{name}: wait after the grace ended"),
        );
        assert_eq!(sent, [(Term, vec![11]), (Kill, vec![11, 22])], "{name}");
    }
}

#[test]
fn the_root_is_read_only_at_a_kill_that_follows_a_term() {
    for (name, sent, root_ended, expected) in [
        ("exited in the grace", &[Term, Kill][..], true, true),
        ("still running at the kill", &[Term, Kill][..], false, false),
        ("killed with no grace", &[Kill][..], true, false),
        ("term alone", &[Term][..], true, false),
    ] {
        let (mut termed, mut ended, mut reads) = (false, false, 0);
        for &signal in sent {
            ended |= ended_before_kill(signal, &mut termed, || {
                reads += 1;
                root_ended
            });
        }
        assert_eq!(ended, expected, "{name}");
        assert_eq!(reads, usize::from(sent == [Term, Kill]), "{name}");
    }
}
