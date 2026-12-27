// codechi:test zut
use super::watch_on;
use crate::{ScriptedWait, Waited};
use std::time::Duration;

#[test]
fn watch_on_answers_a_failed_look_by_what_came_first() {
    for (name, limit, expected) in [
        ("a failed look before any end is a fault", Duration::from_secs(60), Err("boom")),
        ("a failed look past the own limit ends as the limit", Duration::ZERO, Ok(Waited::Limit)),
    ] {
        let mut child = ScriptedWait { answers: [Err(std::io::Error::other("boom"))].into(), ..Default::default() };
        let answer = watch_on(&mut child, limit, None);
        match (answer, expected) {
            (Err(error), Err(text)) => assert!(error.contains(text), "{name}: {error}"),
            (Ok(actual), Ok(expected)) => assert_eq!(actual, expected, "{name}"),
            (actual, expected) => panic!("{name}: got {actual:?}, expected {expected:?}"),
        }
        assert_eq!(child.stops, 1, "{name}");
    }
}
