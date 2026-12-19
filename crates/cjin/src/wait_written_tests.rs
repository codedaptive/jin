// codechi:test zut
use crate::unwritten::Unwritten::*;
use crate::wait_written::wait_written;
use std::sync::mpsc;
use std::time::Instant;

#[test]
fn writer_outcomes() {
    for (sent, disconnected, stopped, expected) in [
        (Some(Ok(())), false, false, "written"),
        (Some(Err(Closed)), false, false, "closed"),
        (None, false, false, "blocked"),
        (None, false, true, "stopped"),
        (None, true, false, "failed"),
    ] {
        let (tx, rx) = mpsc::channel();
        if let Some(result) = sent {
            tx.send(result).unwrap();
        }
        if disconnected {
            drop(tx);
        }
        let actual = match wait_written(&rx, Instant::now(), &|| stopped) {
            Ok(()) => "written",
            Err(Closed) => "closed",
            Err(Blocked) => "blocked",
            Err(Stopped) => "stopped",
            Err(Failed(_)) => "failed",
        };
        assert_eq!(actual, expected);
    }
}
