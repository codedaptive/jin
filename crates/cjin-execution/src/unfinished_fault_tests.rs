// codechi:test zut
use super::unfinished_fault;
use cjin_tracer::{Traced, Unfinished};
use std::time::{Duration, Instant};

#[test]
fn unfinished_fault_respects_the_first_reached_stop() {
    let t0 = Instant::now();
    let at = |seconds| t0 + Duration::from_secs(seconds);
    let mut failed = Vec::new();
    for (label, met, own, bound, stop, code, present, expected) in [
        ("before", 5, Some(10), Some(20), None, None, true, "fault"),
        ("own tie", 10, Some(10), Some(20), None, None, true, "limit"),
        ("past own", 15, Some(10), Some(20), None, None, true, "limit"),
        ("bound tie", 20, None, Some(20), None, None, true, "bound"),
        ("past bound", 25, None, Some(20), None, None, true, "bound"),
        ("own and bound tie", 20, Some(20), Some(20), None, None, true, "limit"),
        ("stop first", 5, Some(10), Some(20), Some(4), None, true, "told"),
        ("stop ties limit", 12, Some(10), Some(20), Some(10), None, true, "told"),
        ("stop after limit", 15, Some(10), Some(20), Some(12), None, true, "limit"),
        ("stop ties bound", 21, None, Some(20), Some(20), None, true, "bound"),
        ("exited", 5, Some(10), Some(20), None, Some(0), true, "none"),
        ("no unfinished", 5, Some(10), Some(20), None, None, false, "none"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let unfinished = present.then_some(Unfinished { cause: "wait failed".into(), met: at(met) });
            let mut run = Traced { code, unfinished: unfinished.clone(), output: "kept".into(), ..Default::default() };
            let (fault, bound_hit) = unfinished_fault(&mut run, own.map(at), bound.map(at), stop.map(at), "x", "x go");
            if expected == "fault" {
                let fault = fault.unwrap();
                assert_eq!(fault.fault.reason, "internal");
                assert_eq!(fault.cause, "x: x go: wait failed");
                assert_eq!(fault.met, at(met));
            } else {
                assert!(fault.is_none());
            }
            assert_eq!(run.told, expected == "told");
            assert_eq!(run.over_limit, if expected == "limit" { own.map(at) } else { None });
            assert_eq!(bound_hit, expected == "bound");
            assert_eq!(run.code, code);
            assert_eq!(run.unfinished, unfinished);
            assert_eq!(run.output, "kept");
            assert!(run.named.is_empty() && run.processes.is_empty());
            assert_eq!(run.signal, None);
            assert_eq!(run.why, "");
            assert!(!run.refused && !run.not_installed);
            assert!(run.fault.is_none());
            assert_eq!(run.wall, Duration::ZERO);
            assert_eq!(run.seen, None);
            assert!(run.created.is_empty() && run.writes.is_empty() && run.reads.is_empty());
            assert!(run.kinds.is_empty() && run.programs.is_empty() && run.unseen.is_empty());
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
