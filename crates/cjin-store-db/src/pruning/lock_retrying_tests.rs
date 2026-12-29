// codechi:test zut
use super::lock_retrying::lock_retrying;
use std::fs::TryLockError::{Error, WouldBlock};
use std::io;

#[test]
fn retries_only_busy_locks_and_pauses_between_attempts() {
    for (name, responses, expected) in [
        ("immediate", vec![Ok(())], (Ok(true), 1, 0)),
        ("released", vec![Err(WouldBlock), Err(WouldBlock), Ok(())], (Ok(true), 3, 2)),
        ("busy", (0..10).map(|_| Err(WouldBlock)).collect(), (Ok(false), 10, 9)),
        ("failure", vec![Err(WouldBlock), Err(Error(io::Error::other("fault")))], (Err(io::ErrorKind::Other), 2, 1)),
    ] {
        let mut responses = responses.into_iter();
        let mut tries = 0;
        let pauses = std::cell::Cell::new(0);
        let result = lock_retrying(
            || {
                assert_eq!(pauses.get(), tries, "{name}: pause before retry");
                tries += 1;
                responses.next().unwrap_or_else(|| panic!("{name}: unexpected retry"))
            },
            || pauses.set(pauses.get() + 1),
        );
        assert_eq!((result.map_err(|e| e.kind()), tries, pauses.get()), expected, "{name}");
    }
}
