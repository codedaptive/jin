// codechi:test zut
use crate::first_stop::first_stop;
use cjin_ting::StopKind::{Bound, Told};
use std::time::{Duration, Instant};

#[test]
fn a_told_stop_must_precede_both_ends() {
    let t = Instant::now();
    let t1 = t + Duration::from_secs(1);
    let t2 = t + Duration::from_secs(2);
    let mut failed = Vec::new();
    for (name, stop, bound, own_end, expected) in [
        ("bound first", None, Some(t), Some(t1), Some(Bound)),
        ("own end first", None, Some(t1), Some(t), None),
        ("ends tied", None, Some(t), Some(t), None),
        ("own end alone", None, None, Some(t), None),
        ("told before both", Some(t), Some(t1), Some(t2), Some(Told)),
        ("told at bound", Some(t), Some(t), Some(t1), Some(Bound)),
        ("told after bound", Some(t1), Some(t), Some(t2), Some(Bound)),
        ("told at own end", Some(t), Some(t1), Some(t), None),
        ("all tied", Some(t), Some(t), Some(t), None),
        ("told alone", Some(t), None, None, Some(Told)),
        ("told before bound without own end", Some(t), Some(t1), None, Some(Told)),
        ("bound before told without own end", Some(t1), Some(t), None, Some(Bound)),
    ] {
        if first_stop(stop, bound, own_end) != expected {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
