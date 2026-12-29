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
        ("an exit first seen before the own limit is kept", Duration::from_secs(60), Ok(Some(status)), Ok(Waited::Exited(status)), 0, 0),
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
fn watch_on_orders_a_pending_child_by_signal_time_not_grace_expiry() {
    let late = Instant::now();
    let end = late - Duration::from_secs(1);
    let early = end - Duration::from_secs(1);
    for (name, at, bound, expected, terms) in [
        ("late signal", late, None, Waited::Limit, 0),
        ("signal at own limit", end, None, Waited::Told, 1),
        ("signal before own limit", early, None, Waited::Told, 1),
        ("signal at earlier bound", early, Some(early), Waited::Bound, 0),
        ("signal at both limits", end, Some(end), Waited::Limit, 0),
    ] {
        let mut child = ScriptedWait { answers: [Ok(None)].into(), ..Default::default() };
        let answer = watch_on(&mut child, end, bound, || Some(at), |told, child| {
            told.step(true, true, || child.term())
        });
        assert_eq!(answer, Ok(expected), "{name}");
        assert_eq!((child.terms, child.stops), (terms, 1), "{name}");
    }
}
