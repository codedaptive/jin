// codechi:test zut
use super::outcome_traced::outcome_traced;
use cjin_tracer::{StartFault, Unfinished};
use procio::Outcome;
use std::ffi::OsStr;
use std::time::{Duration, Instant};

#[test]
fn outcome_traced_maps_outcome_fields() {
    let met = Instant::now();
    let deadline = met + Duration::from_secs(10);
    let mut failed = Vec::new();
    for (label, outcome, start, code, why, told, refused, signal, not_installed, fault, unfinished, over_limit) in [
        ("wait", Outcome::CouldNotFinish { reason: "wait failed".into(), met }, Some(met), None,
            "x could not finish: wait failed", false, false, None, false, None,
            Some(Unfinished { cause: "wait failed".into(), met }), false),
        ("missing", Outcome::NotInstalled, Some(met), None, "x is not installed", false, false, None, true,
            Some(StartFault { reason: "tool-missing".into(), cause: "not installed".into(), met }), None, false),
        ("exited", Outcome::Exited { code: 3 }, None, Some(3), "", false, false, None, false, None, None, false),
        ("told", Outcome::Told, None, None, "Jin was told to stop", true, false, None, false, None, None, false),
        ("not launched", Outcome::NotLaunched, None, None, "Jin was told to stop before it started", true, true, None, false, None, None, false),
        ("hung", Outcome::Hung, None, None, "it stopped answering", false, false, None, false, None, None, false),
        ("limit", Outcome::OverLimit, None, None, "it passed its 10 s deadline", false, false, None, false, None, None, true),
        ("signal", Outcome::KilledByOther { signal: 9 }, None, None, "signal 9", false, false, Some(9), false, None, None, false),
        ("start", Outcome::CouldNotStart { reason: "denied".into() }, Some(met), None, "x could not start: denied", false, false, None, false,
            Some(StartFault { reason: "tool-failed".into(), cause: "denied".into(), met }), None, false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let traced = outcome_traced(&outcome, start, Some(deadline), OsStr::new("x"), Duration::from_secs(10));
            assert_eq!(traced.code, code, "{label}");
            assert_eq!(traced.why, why, "{label}");
            assert_eq!(traced.told, told, "{label}");
            assert_eq!(traced.refused, refused, "{label}");
            assert_eq!(traced.signal, signal, "{label}");
            assert_eq!(traced.not_installed, not_installed, "{label}");
            assert_eq!(traced.fault, fault, "{label}");
            assert_eq!(traced.unfinished, unfinished, "{label}");
            assert_eq!(traced.over_limit, over_limit.then_some(deadline), "{label}");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
