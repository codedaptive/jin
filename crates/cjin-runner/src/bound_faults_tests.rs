// codechi:test zut
use crate::{BoundFaults, Ending, ListingError, MetFault, RunError, StopKind::{Bound, Ended}, Unkept};
use std::time::{Duration, Instant};

const BOUND: &str = "x was stopped at the bound --within gave this invocation. Give a larger --within, or none.";

fn fault(cause: &str, met: Instant) -> MetFault {
    MetFault::new("x", "x", cause, "tool-failed", met)
}

fn causes(faults: &BoundFaults, key: &str) -> Vec<String> {
    std::iter::from_fn(|| faults.take(key)).map(|fault| fault.cause).collect()
}

#[test]
fn take_removes_the_earliest_fault_under_its_key_only() {
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    for (name, recorded, key, expected) in [
        ("the earliest was recorded last", vec![("a", "late", 9), ("a", "early", 2)], "a", vec!["x: x: early", "x: x: late"]),
        ("the earliest was recorded first", vec![("a", "early", 2), ("a", "late", 9)], "a", vec!["x: x: early", "x: x: late"]),
        ("another key holds an earlier one", vec![("b", "other", 1), ("a", "own", 5)], "a", vec!["x: x: own"]),
        ("only another key holds one", vec![("b", "other", 1)], "a", vec![]),
    ] {
        let faults = BoundFaults::default();
        for (key, cause, seconds) in recorded {
            faults.record(key, fault(cause, at(seconds)));
        }
        assert_eq!(causes(&faults, key), expected, "{name}");
        assert_eq!(faults.take(key), None, "{name}");
    }
}

#[test]
fn drain_empties_every_key_in_the_order_the_faults_were_met() {
    let start = Instant::now();
    let faults = BoundFaults::default();
    for (key, cause, seconds) in [("a", "third", 9), ("b", "second", 5), ("a", "first", 2), ("b", "first", 2)] {
        faults.record(key, fault(cause, start + Duration::from_secs(seconds)));
    }
    let drained: Vec<_> = BoundFaults::drain_together(&[&faults]).into_iter().map(|fault| fault.cause).collect();
    assert_eq!(drained, ["x: x: first", "x: x: second", "x: x: third"]);
    assert_eq!((faults.take("a"), faults.take("b")), (None, None));
    assert_eq!(BoundFaults::drain_together(&[&faults]), Vec::new());
    for (key, cause) in [("a", "copy"), ("a", "other"), ("b", "copy")] {
        faults.record(key, fault(cause, start));
    }
    let drained: Vec<_> = BoundFaults::drain_together(&[&faults]).into_iter().map(|fault| fault.cause).collect();
    assert_eq!(drained, ["x: x: copy", "x: x: other"]);
    for (key, cause, seconds) in [("a", "boom", 9), ("b", "boom", 2), ("a", "other", 5)] {
        faults.record(key, fault(cause, start + Duration::from_secs(seconds)));
    }
    let drained: Vec<_> = BoundFaults::drain_together(&[&faults]).into_iter().map(|fault| (fault.cause, fault.met)).collect();
    assert_eq!(drained, [
        ("x: x: boom".to_owned(), start + Duration::from_secs(2)),
        ("x: x: other".to_owned(), start + Duration::from_secs(5)),
    ]);
    for (key, cause) in [("b", "second-key-first"), ("a", "first-key-second")] {
        faults.record(key, fault(cause, start));
    }
    let drained: Vec<_> = BoundFaults::drain_together(&[&faults]).into_iter().map(|fault| fault.cause).collect();
    assert_eq!(drained, ["x: x: second-key-first", "x: x: first-key-second"]);
}

#[test]
fn drain_together_empties_stores_in_met_and_record_order() {
    let at = Instant::now();
    let one = BoundFaults::default();
    let two = BoundFaults::default();
    one.record("b", fault("one", at));
    two.record("a", fault("two", at));
    one.record("c", fault("three", at));
    two.record("d", fault("early", at - Duration::from_secs(1)));
    let drained: Vec<_> = BoundFaults::drain_together(&[&one, &two])
        .into_iter().map(|fault| fault.cause).collect();
    assert_eq!(drained, ["x: x: early", "x: x: one", "x: x: two", "x: x: three"]);
    assert_eq!(BoundFaults::drain_together(&[&one]), Vec::new());
    assert_eq!(BoundFaults::drain_together(&[&two]), Vec::new());
}

#[test]
fn pass_moves_the_earliest_fault_and_keeps_when_it_was_added() {
    let at = Instant::now();
    for (name, from, passed, b, a) in [
        ("added before the target's own", "a", true, vec!["x: x: passed", "x: x: later"], vec!["x: x: stays", "x: x: stays-late"]),
        ("nothing under the key", "z", false, vec!["x: x: later"], vec!["x: x: passed", "x: x: stays", "x: x: stays-late"]),
    ] {
        let faults = BoundFaults::default();
        faults.record("a", fault("stays-late", at + Duration::from_secs(5)));
        faults.record("a", fault("passed", at));
        faults.record("a", fault("stays", at));
        faults.record("b", fault("later", at));
        assert_eq!(faults.pass(from, "b"), passed, "{name}");
        assert_eq!(causes(&faults, "b"), b, "{name}");
        assert_eq!(causes(&faults, "a"), a, "{name}");
    }
}

#[test]
fn move_to_gives_every_target_each_fault_and_empties_the_source() {
    let met = Instant::now();
    for (name, targets, a, b) in [
        ("two targets", vec!["a", "b"], vec!["x: x: own", "x: x: moved"], vec!["x: x: moved"]),
        ("one target", vec!["b"], vec!["x: x: own"], vec!["x: x: moved"]),
    ] {
        let faults = BoundFaults::default();
        faults.record("a", fault("own", met));
        faults.record("workspace", fault("moved", met + Duration::from_secs(1)));
        faults.move_to("workspace", &targets.into_iter().map(String::from).collect::<Vec<_>>());
        assert_eq!(faults.take("workspace"), None, "{name}");
        assert_eq!(causes(&faults, "a"), a, "{name}");
        assert_eq!(causes(&faults, "b"), b, "{name}");
    }
}

#[test]
fn keep_moves_the_fault_out_of_the_ended_process() {
    let met = Instant::now();
    for (name, held) in [("a fault", Some(fault("boom", met))), ("no fault", None)] {
        let faults = BoundFaults::default();
        let mut ended = crate::Ended {
            seen: met, status: None, stdout: String::new(), stderr: String::new(), limit: Duration::from_secs(5),
            bounded: true, cut: true, held: false, stop: None, fault: held.clone(), limit_met: None,
        };
        faults.keep("a", &mut ended);
        assert_eq!(ended.fault, None, "{name}");
        assert_eq!(faults.take("a"), held, "{name}");
    }
}

#[test]
fn attach_listing_adds_the_keys_fault_to_a_bound_cut_without_one() {
    let met = Instant::now();
    let pending = |stop, faults, unkept| ListingError::Pending {
        message: BOUND.into(), tracer_reason: Some("tracer lost input".into()), tests: vec!["t".into()], stop, faults, unkept,
    };
    let recorded = fault("recorded", met);
    let own = fault("own", met);
    let later = fault("later mark", met + Duration::from_secs(1));
    let changed = Some(Unkept::Changed("src/a.rs".into()));
    for (name, key, error, expected, left) in [
        ("at the bound, unchanged", "a", pending(Some(Bound), vec![], None), pending(Some(Bound), vec![recorded.clone()], None), None),
        ("at the bound, changed", "a", pending(Some(Bound), vec![], changed.clone()), pending(Some(Bound), vec![recorded.clone()], changed), None),
        ("at the bound, late reports", "a", pending(Some(Bound), vec![], Some(Unkept::LateReports)), pending(Some(Bound), vec![recorded.clone()], Some(Unkept::LateReports)), None),
        ("at the bound with its own fault", "a", pending(Some(Bound), vec![own.clone()], None), pending(Some(Bound), vec![own.clone()], None), Some(recorded.clone())),
        ("at the bound with two faults", "a", pending(Some(Bound), vec![own.clone(), later.clone()], None),
            pending(Some(Bound), vec![own, later], None), Some(recorded.clone())),
        ("at the bound under another key", "b", pending(Some(Bound), vec![], None), pending(Some(Bound), vec![], None), Some(recorded.clone())),
        ("told to stop", "a", pending(Some(Ended), vec![], None), pending(Some(Ended), vec![], None), Some(recorded.clone())),
        ("not stopped", "a", pending(None, vec![], None), pending(None, vec![], None), Some(recorded.clone())),
        ("fatal", "a", ListingError::Fatal(BOUND.into()), ListingError::Fatal(BOUND.into()), Some(recorded)),
    ] {
        let faults = BoundFaults::default();
        faults.record("a", fault("recorded", met));
        assert_eq!(faults.attach_listing(key, error), expected, "{name}");
        assert_eq!(faults.take("a"), left, "{name}");
    }
}

#[test]
fn attach_run_adds_the_keys_fault_to_a_bound_cut_without_one() {
    let met = Instant::now();
    let bounded = |stop, fault| RunError::from(Ending::Bounded { message: BOUND.into(), stop })
        .with_kept(vec![None]).with_fault(fault);
    let never = |stop, fault| RunError::from(Ending::NeverStarted { message: BOUND.into(), stop }).with_fault(fault);
    let recorded = Some(fault("recorded", met));
    let own = Some(fault("own", met));
    for (name, key, error, expected, left) in [
        ("never started at the bound", "a", never(Bound, None), never(Bound, recorded.clone()), None),
        ("never started after refusal", "a", never(crate::StopKind::Refused, None), never(crate::StopKind::Refused, None), recorded.clone()),
        ("at the bound", "a", bounded(Bound, None), bounded(Bound, recorded.clone()), None),
        ("at the bound with its own fault", "a", bounded(Bound, own.clone()), bounded(Bound, own), recorded.clone()),
        ("at the bound under another key", "b", bounded(Bound, None), bounded(Bound, None), recorded.clone()),
        ("told to stop", "a", bounded(Ended, None), bounded(Ended, None), recorded.clone()),
        ("fatal", "a", RunError::from(Ending::Fatal(BOUND.into())),
            RunError::from(Ending::Fatal(BOUND.into())), recorded.clone()),
    ] {
        let faults = BoundFaults::default();
        faults.record("a", fault("recorded", met));
        assert_eq!(faults.attach_run(key, error), expected, "{name}");
        assert_eq!(faults.take("a"), left, "{name}");
    }
}
