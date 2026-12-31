use std::cell::Cell;
use std::time::{Duration, Instant};

use super::signal_tracees;
use crate::grace_end::grace_end;
use crate::trace::linux::sys::{SIGKILL, SIGTERM};
use crate::trace::linux::tracer::Tracer;
use crate::trace::linux::wait_event::WaitEvent;
use crate::StopCause::{Hung, OverLimit, Told};

#[test]
fn signal_tracees_kills_at_the_first_boundary() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let immediate = &[(3_000, 11, SIGKILL)][..];
    let full = &[(3_000, 11, SIGTERM), (5_000, 11, SIGKILL)][..];
    let cut = &[(3_000, 11, SIGTERM), (4_000, 11, SIGKILL)][..];
    let leftovers = &[(3_000, 22, SIGKILL)][..];
    let exited = &[
        (3_000, 11, SIGTERM), (3_000, 22, SIGTERM), (3_999, 33, SIGTERM),
        (5_000, 22, SIGKILL), (5_000, 33, SIGKILL),
    ][..];
    let kept = &[
        (3_000, 22, SIGTERM), (3_500, 33, SIGTERM), (5_000, 22, SIGKILL), (5_000, 33, SIGKILL),
    ][..];
    let kept_cut = &[
        (3_000, 22, SIGTERM), (3_500, 33, SIGTERM), (4_000, 22, SIGKILL), (4_000, 33, SIGKILL),
    ][..];
    for (name, cause, signalled, limit, exit, second, expected) in [
        ("told", Some(Told), Some(3_000), None, None, None, full),
        ("limit in grace", Some(Told), Some(3_000), Some(4_000), None, None, cut),
        ("limit at the end of the grace", Some(Told), Some(3_000), Some(5_000), None, None, full),
        ("second stop", Some(Told), Some(3_000), None, None, Some(4_000), cut),
        ("plain limit", Some(OverLimit), None, Some(3_000), None, None, immediate),
        ("hung", Some(Hung), None, None, None, None, immediate),
        ("leftovers", None, None, None, Some(3_000), None, leftovers),
        ("root ended before the signal", None, Some(3_500), None, Some(3_000), None, leftovers),
        ("root exits in grace", Some(Told), Some(3_000), None, Some(3_500), None, exited),
        ("root ended, first seen at the signal", None, Some(3_000), None, Some(3_000), None, kept),
        ("root ended in the grace", None, Some(2_000), None, Some(3_000), None, kept_cut),
        ("root ended, limit in grace", None, Some(3_000), Some(4_000), Some(3_000), None, kept_cut),
        ("root ended, limit passed", None, Some(3_000), Some(3_000), Some(3_000), None, leftovers),
        ("root ended, second stop", None, Some(3_000), None, Some(3_000), Some(4_000), kept_cut),
    ] {
        let now = Cell::new(3_000);
        let ended = (exit == Some(3_000)).then_some(WaitEvent::Exited { code: 0 });
        let mut tracer = Tracer {
            root: 11,
            named_reads: false,
            groups: Default::default(),
            processes: Default::default(),
            pending: Default::default(),
            tracees: match exit {
                Some(3_000) => [(22, false)].into(),
                Some(_) => [(11, false), (22, false)].into(),
                None => [(11, false)].into(),
            },
            read: Default::default(),
            kinds: Default::default(),
            unresolved: Default::default(),
            unseen: Vec::new(),
            root_end: ended,
        };
        let grace = grace_end(cause, signalled.map(at), limit.map(at), at(now.get()), false);
        let mut sent = Vec::new();
        let mut steps = [3_500, 3_999, 4_000, 4_999, 5_000].into_iter();
        let reported = signal_tracees(
            &mut tracer,
            grace,
            || (at(now.get()), second.is_some_and(|ms| now.get() >= ms)),
            |pid, signal| sent.push((now.get(), pid, signal)),
            |tracer, killing| {
                if killing && now.get() != 3_500 {
                    return false;
                }
                now.set(steps.next().unwrap_or_else(|| panic!("{name}: waited past grace")));
                if exit == Some(now.get()) {
                    tracer.root_end = Some(WaitEvent::Exited { code: 0 });
                    tracer.tracees.remove(&tracer.root);
                } else if tracer.root_end.is_some() {
                    tracer.tracees.insert(33, false);
                }
                true
            },
        );
        sent.sort_unstable();
        assert_eq!(sent, expected, "{name}");
        assert_eq!(reported, exit.is_some(), "{name}");
    }
}

#[test]
fn only_a_root_that_exited_before_the_kill_is_reported_exited() {
    let start = Instant::now();
    let deadline = start + Duration::from_secs(2);
    for (name, root_end, before_kill, expected) in [
        ("own exit in the grace", WaitEvent::Exited { code: 3 }, true, true),
        ("ended by TERM in the grace", WaitEvent::Killed { signal: SIGTERM }, true, false),
        ("killed child's status after the kill", WaitEvent::Exited { code: 137 }, false, false),
    ] {
        let mut tracer = Tracer {
            root: 11,
            named_reads: false,
            groups: Default::default(),
            processes: Default::default(),
            pending: Default::default(),
            tracees: [(11, false)].into(),
            read: Default::default(),
            kinds: Default::default(),
            unresolved: Default::default(),
            unseen: Vec::new(),
            root_end: None,
        };
        let now = Cell::new(start);
        let mut end = Some(root_end);
        let reported = signal_tracees(
            &mut tracer,
            Some(deadline),
            || (now.get(), false),
            |_, _| {},
            |tracer, killing| {
                if killing || before_kill {
                    tracer.root_end = end.take();
                    tracer.tracees.remove(&tracer.root);
                } else {
                    now.set(deadline);
                }
                true
            },
        );
        assert_eq!(reported, expected, "{name}");
    }
}
