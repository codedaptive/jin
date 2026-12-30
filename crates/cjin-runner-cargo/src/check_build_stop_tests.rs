use super::reached_build_limit;
use cjin_tracer::{Traced, Unfinished};
use std::time::{Duration, Instant};

#[test]
fn build_deadline_uses_the_trace_or_the_full_wall_limit_not_the_observation() {
    let begun = Instant::now();
    let at = |seconds| begun + Duration::from_secs(seconds);
    let hung = Traced { wall: Duration::from_secs(18), seen: Some(at(19)), ..Default::default() };
    for (name, trace, expected) in [
        ("tracer deadline", Traced { over_limit: Some(at(12)), ..hung.clone() }, Some(at(12))),
        ("wall exceeded", hung.clone(), Some(at(10))),
        ("wall tie", Traced { wall: Duration::from_secs(10), ..hung.clone() }, Some(at(10))),
        ("short wait", Traced { wall: Duration::from_secs(9), ..hung.clone() }, None),
        ("failed wait before limit", Traced {
            unfinished: Some(Unfinished { cause: "wait failed".into(), met: at(9) }), ..hung.clone()
        }, None),
        ("exit", Traced { code: Some(101), ..hung.clone() }, None),
        ("signal", Traced { signal: Some(9), ..hung.clone() }, None),
        ("told", Traced { told: true, ..hung }, None),
    ] {
        assert_eq!(reached_build_limit(&trace, begun, Duration::from_secs(10)), expected, "{name}");
    }
}
