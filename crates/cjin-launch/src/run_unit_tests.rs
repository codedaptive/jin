// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use std::cell::RefCell;

#[test]
fn run_unit_saves_each_run_before_the_next_launch() {
    let cases = ["a", "b", "c"].map(|id| TestCase {
        id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
    });
    let run = |outcome: &str| TestRun {
        reason: None,
        input_gap: 0, outcome: outcome.into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
        untracked: Vec::new(),
    };
    let partial = || Err(RunError::Partial(vec![Some(run("fail")), None]));
    let met = MetFault::new("swift", "swift test", "wait failed", "tool-failed", std::time::Instant::now());
    let faulted = |count| Err(RunError::Bounded {
        message: "time".into(), stop: StopKind::Bound, kept: vec![None; count], fault: Some(met.clone()),
    });
    for (label, count, script, expected) in [
        ("never started on both cases", 2, vec![Err(RunError::NeverStarted {
            message: "time".into(), stop: StopKind::Bound, fault: Some(met.clone()),
        })], "run a,b; stop; save a:never:Bound+fault,b:never:Bound+fault"),
        ("never started on retry", 2, vec![partial(), Err(RunError::NeverStarted {
            message: "time".into(), stop: StopKind::Refused, fault: None,
        })], "run a,b; save a:fail; run b; stop; save b:never:Refused"),
        ("bound fault on both cases", 2, vec![faulted(2)], "run a,b; stop; save a:Bound+fault,b:Bound+fault"),
        ("bound fault on retry", 2, vec![partial(), faulted(1)], "run a,b; save a:fail; run b; stop; save b:Bound+fault"),
        ("attempt refused", 2, vec![], "run a,b; final a:none,b:none"),
        ("partial", 2, vec![partial(), Ok(vec![run("pass")])],
            "run a,b; save a:fail; run b; save b:pass"),
        ("split", 3, vec![Ok(vec![run("pass")]), Ok(vec![run("pass"), run("pass")])],
            "run a,b,c; save a:pass; run b,c; save b:pass,c:pass"),
        ("later part fatal", 3, vec![Ok(vec![run("pass")]), Err(RunError::Fatal("lost".into()))],
            "run a,b,c; save a:pass; run b,c; stop; save b:fatal; final c:none"),
        ("relearn keeps only failure", 2, vec![partial(), Ok(vec![run("fail")])],
            "run a,b; save a:fail; run b; save b:fail"),
        ("bound", 2, vec![Err(RunError::Bounded {
            message: "time".into(), stop: StopKind::Bound, kept: vec![Some(run("pass")), None], fault: None,
        })], "run a,b; stop; save a:pass,b:Bound"),
        ("bound after every case kept", 2, vec![Err(RunError::Bounded {
            message: "time".into(), stop: StopKind::Bound, kept: vec![Some(run("pass")), Some(run("pass"))], fault: None,
        })], "run a,b; stop; save a:pass,b:pass"),
        ("bound fault after every case kept", 2, vec![Err(RunError::Bounded {
            message: "time".into(), stop: StopKind::Bound, kept: vec![Some(run("pass")), Some(run("pass"))], fault: Some(met.clone()),
        })], "run a,b; stop; save a:pass,b:pass late"),
        ("bound fault keeps the retried run", 2, vec![partial(), Err(RunError::Bounded {
            message: "time".into(), stop: StopKind::Bound, kept: vec![Some(run("pass"))], fault: Some(met.clone()),
        })], "run a,b; save a:fail; run b; stop; save b:pass late"),
        ("refused retry", 2, vec![partial(), Err(RunError::Bounded {
            message: "time".into(), stop: StopKind::Refused, kept: vec![None], fault: None,
        })], "run a,b; save a:fail; run b; stop; save b:Refused"),
        ("no clear result, retried alone, then pass", 2, vec![Err(RunError::unknown("a")), Ok(vec![run("pass")]), Ok(vec![run("pass")])],
            "run a,b; run a; save a:pass; run b; save b:pass"),
        ("no clear result, retried alone, then error", 2, vec![Err(RunError::unknown("a")), Ok(vec![run("error")]), Ok(vec![run("fail")])],
            "run a,b; run a; save a:error; run b; save b:fail"),
    ] {
        let unit: Vec<_> = cases[..count].iter().collect();
        let events = RefCell::new(Vec::new());
        let mut script = script.into_iter();
        let log = |kind: &str, batch: Batch, late: Option<MetFault>| {
            let entries = batch.into_iter().map(|(at, result)| {
                let outcome = match result {
                    Some(Ok(run)) => run.outcome,
                    Some(Err(RunError::Fatal(_))) => "fatal".into(),
                    Some(Err(RunError::Bounded { stop, kept, fault, .. })) if kept.is_empty() => match fault {
                        Some(fault) => {
                            assert_eq!(fault, met, "{label}");
                            format!("{stop:?}+fault")
                        }
                        None => format!("{stop:?}"),
                    },
                    Some(Err(RunError::NeverStarted { stop, fault, .. })) => match fault {
                        Some(fault) => {
                            assert_eq!(fault, met, "{label}");
                            format!("never:{stop:?}+fault")
                        }
                        None => format!("never:{stop:?}"),
                    },
                    Some(Err(_)) => panic!("{label}: unexpected error"),
                    None => "none".into(),
                };
                format!("{}:{outcome}", unit[at].id)
            }).collect::<Vec<_>>();
            let mut event = format!("{kind} {}", entries.join(","));
            if let Some(fault) = late {
                assert_eq!(fault, met, "{label}");
                event.push_str(" late");
            }
            events.borrow_mut().push(event);
        };
        let pending = run_unit(&unit, || true, |_| true, || events.borrow_mut().push("stop".into()), |group| {
            let ids = group.iter().map(|case| case.id.as_str()).collect::<Vec<_>>();
            events.borrow_mut().push(format!("run {}", ids.join(",")));
            script.next()
        }, |batch, late| {
            log("save", batch, late);
            true
        });
        if !pending.is_empty() { log("final", pending, None); }
        assert_eq!(events.into_inner().join("; "), expected, "{label}");
    }
}
