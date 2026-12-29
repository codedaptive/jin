// codechi:test zut
use std::time::Instant;

use super::tracer::Tracer;
use super::watch_traced::watch_traced;
use crate::{Cmd, Outcome, RunSpec};

#[test]
fn watch_traced_records_a_failed_wait_after_start() {
    let spec = RunSpec::new(Cmd::new("example-program"), "unused.log".into());
    let mut tracer = Tracer {
        root: 12345,
        named_reads: false,
        groups: Default::default(),
        processes: Default::default(),
        pending: Default::default(),
        tracees: Default::default(),
        read: Default::default(),
        kinds: Default::default(),
        unresolved: Default::default(),
        unseen: Vec::new(),
        root_end: None,
    };
    let before = Instant::now();
    let crate::watched::Watched { outcome, seen, .. } = watch_traced(&spec, &mut tracer, before);
    let after = Instant::now();
    match outcome {
        Outcome::CouldNotFinish { reason, met } => {
            assert_eq!(reason, "could not wait for example-program", "no tracees: reason");
            assert!(before <= met && met <= after, "no tracees: met {met:?}");
        }
        other => panic!("no tracees: expected CouldNotFinish, got {other:?}"),
    }
    assert_eq!(seen, None, "no tracees: seen");
}
