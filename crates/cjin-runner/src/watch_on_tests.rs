// codechi:test zut
use super::watch_on;
use crate::{wait_stoppable::Waitable, ScriptedWait, Waited};
use std::time::{Duration, Instant};

#[test]
fn watch_on_answers_a_look_by_what_came_first() {
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt;
    let status = std::process::ExitStatus::from_raw(0);
    for (name, limit, answer, expected, stops, ends) in [
        ("a pending child at the own limit is stopped", Duration::ZERO, Ok(None), Ok(Waited::Limit), 1, 0),
        ("a failed look before any end is a fault", Duration::from_secs(60), Err(std::io::Error::other("boom")), Err("boom"), 1, 0),
        ("a failed look past the own limit ends as the limit", Duration::ZERO, Err(std::io::Error::other("boom")), Ok(Waited::Limit), 1, 0),
        ("an exit first seen past the own limit is the limit's", Duration::ZERO, Ok(Some(status)), Ok(Waited::Limit), 0, 1),
        ("an exit first seen before the own limit is kept", Duration::from_secs(60), Ok(Some(status)), Ok(Waited::Exited(status)), 0, 1),
    ] {
        let mut child = ScriptedWait { answers: [answer].into(), ..Default::default() };
        let answer = watch_on(&mut child, Instant::now() + limit, None, || None, |_, _| false);
        match (answer, expected) {
            (Err(error), Err(text)) => assert!(error.contains(text), "{name}: {error}"),
            (Ok(actual), Ok(expected)) => assert_eq!(actual, expected, "{name}"),
            (actual, expected) => panic!("{name}: got {actual:?}, expected {expected:?}"),
        }
        assert_eq!((child.stops, child.ends), (stops, ends), "{name}");
    }
}

#[test]
fn watch_on_stops_at_the_bound_before_the_own_limit() {
    let bound = Instant::now();
    let end = bound + Duration::from_secs(60);
    for (at, expected) in [
        (None, Waited::Bound),
        (Some(bound - Duration::from_millis(1)), Waited::Told),
    ] {
        let mut child = ScriptedWait { answers: [Ok(None)].into(), ..Default::default() };
        let answer = watch_on(&mut child, end, Some(bound), || at, |told, child| {
            told.step(true, false, || child.term())
        });
        assert_eq!(answer, Ok(expected));
        assert_eq!((child.terms, child.stops, child.looks), (0, 1, 0));
    }
}

#[test]
fn watch_on_orders_a_pending_child_by_signal_time_not_grace_expiry() {
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt;
    let status = std::process::ExitStatus::from_raw(0);
    let now = Instant::now();
    let end = now - Duration::from_secs(1);
    let early = end - Duration::from_secs(1);
    let ahead = now + Duration::from_secs(60);
    for (name, limit, at, bound, due, expected, terms, stops) in [
        ("late signal", end, now, None, true, Waited::Limit, 0, 1),
        ("signal at own limit", end, end, None, true, Waited::Told, 0, 1),
        ("signal before own limit", end, early, None, true, Waited::Told, 0, 1),
        ("signal at earlier bound", end, early, Some(early), true, Waited::Bound, 0, 1),
        ("signal at both limits", end, end, Some(end), true, Waited::Limit, 0, 1),
        ("limit inside grace", end, end - Duration::from_millis(100), None, false, Waited::Told, 0, 1),
        ("kill already due", ahead, early, None, true, Waited::Told, 0, 1),
        ("first poll inside grace", ahead, now, None, false, Waited::Exited(status), 1, 0),
    ] {
        let mut child = ScriptedWait { answers: [Ok(None), Ok(Some(status))].into(), ..Default::default() };
        let answer = watch_on(&mut child, limit, bound, || Some(at), |told, child| {
            told.step(true, due, || child.term())
        });
        assert_eq!(answer, Ok(expected), "{name}");
        assert_eq!((child.terms, child.stops), (terms, stops), "{name}");
    }
}

#[derive(Clone)]
struct ExitingRoot {
    now: Instant,
    exit: Instant,
    status: std::process::ExitStatus,
    second: Option<Instant>,
    events: Vec<(&'static str, Instant)>,
}

impl Waitable for ExitingRoot {
    fn now(&self) -> Instant { self.now }
    fn pause(&mut self, delay: Duration) { self.now += delay; }
    fn second_stop(&self) -> bool { self.second.is_some_and(|at| self.now >= at) }
    fn has_family(&self) -> bool { true }
    fn look(&mut self) {}
    fn try_wait(&mut self) -> std::io::Result<Option<std::process::ExitStatus>> {
        assert!(self.now <= self.exit, "polled a reaped root");
        Ok((self.now == self.exit).then_some(self.status))
    }
    fn stop_tree(&mut self) { panic!("killed the root") }
    fn term(&mut self) { self.events.push(("term tree", self.now)); }
    fn term_left(&mut self) { self.events.push(("term descendants", self.now)); }
    fn end_family(&mut self) { self.events.push(("kill descendants", self.now)); }
}

#[test]
fn both_waits_keep_the_descendants_grace_from_onset_not_root_exit() {
    use crate::{wait_stoppable::wait_on, WaitEnd};
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt;
    use std::process::ExitStatus;

    let start = Instant::now();
    let ms = |n| start + Duration::from_millis(n);
    let onset = ms(10);
    let code = ExitStatus::from_raw(3 << 8);
    let kept = Waited::Exited(code);
    for (name, exit, status, limit, bound, second, result, kill) in [
        ("clean exit before onset", 0, ExitStatus::from_raw(0), 5000, None, None, Waited::Exited(ExitStatus::from_raw(0)), Some(0)),
        ("failure before onset", 0, code, 5000, None, None, kept.clone(), Some(0)),
        ("first seen at onset", 10, code, 5000, None, None, kept.clone(), Some(2010)),
        #[cfg(unix)]
        ("TERM", 20, ExitStatus::from_raw(15), 5000, None, None, Waited::Told, Some(2010)),
        ("own exit", 20, code, 5000, None, None, kept.clone(), Some(2010)),
        ("limit cuts grace", 20, code, 853, Some(930), None, kept.clone(), Some(853)),
        ("bound cuts grace", 20, code, 930, Some(853), None, kept.clone(), Some(853)),
        ("second stop", 20, code, 930, Some(853), Some(410), kept, Some(410)),
    ] {
        let now = ms(exit.min(10));
        let mut root = ExitingRoot { now, exit: ms(exit), status, second: second.map(ms), events: vec![] };
        let mut watched = root.clone();
        let at = || Some(onset);
        let answer = watch_on(&mut watched, ms(limit), bound.map(ms), at, |stop, child| {
            stop.step(true, false, || child.term())
        });
        assert_eq!(answer, Ok(result), "{name}");
        let end = wait_on(&mut root, (Some(ms(limit)), bound.map(ms)), procio::stop_by, true,
            || (now >= onset, false), at, |ended| assert_eq!(ended, exit >= 10, "{name}"));
        assert_eq!(end, Ok(if exit >= 10 { WaitEnd::Stopped } else { WaitEnd::Exited(status) }), "{name}");
        let expected = kill.map_or_else(Vec::new, |when| {
            if exit < 10 {
                vec![("kill descendants", ms(when))]
            } else {
                vec![(if exit == 10 { "term descendants" } else { "term tree" }, onset), ("kill descendants", ms(when))]
            }
        });
        assert_eq!(watched.events, expected, "watch_on: {name}");
        assert_eq!(root.events, expected, "wait_on: {name}");
    }
}
