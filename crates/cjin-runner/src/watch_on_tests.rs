// codechi:test zut
use super::watch_on;
use crate::{ScriptedWait, Waited};
use std::time::Duration;

#[test]
fn watch_on_answers_a_look_by_what_came_first() {
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt;
    let status = std::process::ExitStatus::from_raw(0);
    for (name, limit, answer, expected, stops, ends) in [
        ("a failed look before any end is a fault", Duration::from_secs(60), Err(std::io::Error::other("boom")), Err("boom"), 1, 0),
        ("a failed look past the own limit ends as the limit", Duration::ZERO, Err(std::io::Error::other("boom")), Ok(Waited::Limit), 1, 0),
        ("an exit first seen past the own limit is the limit's", Duration::ZERO, Ok(Some(status)), Ok(Waited::Limit), 0, 1),
        ("an exit first seen before the own limit is kept", Duration::from_secs(60), Ok(Some(status)), Ok(Waited::Exited(status)), 0, 0),
    ] {
        let mut child = ScriptedWait { answers: [answer].into(), ..Default::default() };
        let answer = watch_on(&mut child, limit, None);
        match (answer, expected) {
            (Err(error), Err(text)) => assert!(error.contains(text), "{name}: {error}"),
            (Ok(actual), Ok(expected)) => assert_eq!(actual, expected, "{name}"),
            (actual, expected) => panic!("{name}: got {actual:?}, expected {expected:?}"),
        }
        assert_eq!((child.stops, child.ends), (stops, ends), "{name}");
    }
}
