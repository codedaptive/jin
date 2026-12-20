// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_runner::Reason;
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
    let retry_both = || Err(RunError::Partial(vec![None, None]));
    let pass = || Ok(vec![TestRun { reason: Some(Reason::Reported), ..run("pass") }]);
    for (label, count, script, expected) in [
        ("both retries pass", 2, vec![retry_both(), pass(), pass()],
            "run a,b; run a; save a:pass:reported; run b; save b:pass:reported"),
        ("second retry killed", 2, vec![retry_both(), pass(),
            Err(RunError::no_result(&cases[1].id, Reason::Signal("SIGKILL".into())))],
            "run a,b; run a; save a:pass:reported; run b; save b:error:signal SIGKILL"),
        ("partial", 2, vec![partial(), Ok(vec![run("pass")])],
            "run a,b; save a:fail; run b; save b:pass"),
        ("split", 3, vec![Ok(vec![run("pass")]), Ok(vec![run("pass"), run("pass")])],
            "run a,b,c; save a:pass; run b,c; save b:pass,c:pass"),
        ("later part fatal", 3, vec![Ok(vec![run("pass")]), Err(RunError::Fatal("lost".into()))],
            "run a,b,c; save a:pass; run b,c; stop; save b:fatal; final c:none"),
        ("relearn keeps only failure", 2, vec![partial(), Ok(vec![run("fail")])],
            "run a,b; save a:fail; run b; save b:fail"),
        ("bound", 2, vec![Err(RunError::Bounded {
            message: "time".into(), kept: vec![Some(run("pass")), None],
        })], "run a,b; stop; save a:pass,b:bounded"),
    ] {
        let unit: Vec<_> = cases[..count].iter().collect();
        let events = RefCell::new(Vec::new());
        let mut script = script.into_iter();
        let log = |kind: &str, batch: Batch| {
            let entries = batch.into_iter().map(|(at, result)| {
                let outcome = match result {
                    Some(Ok(run)) => match run.reason {
                        Some(reason) => format!("{}:{reason}", run.outcome),
                        None => run.outcome,
                    },
                    Some(Err(RunError::Fatal(_))) => "fatal".into(),
                    Some(Err(RunError::Bounded { kept, .. })) if kept.is_empty() => "bounded".into(),
                    Some(Err(RunError::Unknown { reason, .. })) => format!("error:{reason}"),
                    Some(Err(_)) => panic!("{label}: unexpected error"),
                    None => "none".into(),
                };
                format!("{}:{outcome}", unit[at].id)
            }).collect::<Vec<_>>();
            events.borrow_mut().push(format!("{kind} {}", entries.join(",")));
        };
        let pending = run_unit(&unit, |_| true, || events.borrow_mut().push("stop".into()), |group| {
            let ids = group.iter().map(|case| case.id.as_str()).collect::<Vec<_>>();
            events.borrow_mut().push(format!("run {}", ids.join(",")));
            script.next()
        }, |batch| {
            log("save", batch);
            true
        });
        if !pending.is_empty() { log("final", pending); }
        assert_eq!(events.into_inner().join("; "), expected, "{label}");
    }
}
