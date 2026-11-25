//! Tests of `Error::source` for `ProcError`. Adapted from Temperare's procio v0.3.0.

use std::error::Error;
use std::io;
use std::time::Duration;

use crate::ProcError;

#[test]
fn spawn_has_the_io_error_as_source() {
    let err = ProcError::Spawn { program: "git".into(), io: io::Error::other("pipe closed") };
    assert_eq!(err.source().map(ToString::to_string), Some("pipe closed".to_string()));
}

#[test]
fn not_found_and_timed_out_have_no_source() {
    let rows = [
        ProcError::NotFound { program: "git".into() },
        ProcError::TimedOut { program: "git".into(), after: Duration::from_secs(1) },
    ];
    for err in rows {
        assert!(err.source().is_none(), "{err:?}");
    }
}
