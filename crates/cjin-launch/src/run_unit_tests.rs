// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_runner::Unkept;
use std::cell::RefCell;

#[test]
fn missing_group_results_keep_their_offsets_through_retries_and_the_final_part() {
    let cases = ["a", "b", "c"].map(|id| TestCase {
        id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
    });
    let mut replies = [
        Err(RunError::from(Ending::Partial).with_kept(vec![None, None])),
        Err(RunError::from(Ending::Partial).with_kept(vec![None])),
        Ok(vec![]),
        Err(RunError::from(Ending::Partial)),
    ].into_iter();
    let mut calls = Vec::new();
    let mut saved = Vec::new();
    let pending = run_unit(&cases.each_ref(), || true, |_| true, || panic!("unexpected stop"), |unit| {
        calls.push((unit[0].id.clone(), unit.len()));
        replies.next()
    }, |batch, _| { saved.extend(batch); true });
    assert!(pending.is_empty());
    assert_eq!(calls, [("a".to_owned(), 3), ("a".to_owned(), 1), ("b".to_owned(), 1), ("c".to_owned(), 1)]);
    assert!(matches!(saved.as_slice(), [
        (0, Some(Err(RunError { ending: Ending::Unknown { .. }, .. }))),
        (1, Some(Err(RunError { ending: Ending::Unknown { .. }, .. }))),
        (2, Some(Err(RunError { ending: Ending::Partial, .. }))),
    ]));
}

#[test]
fn run_unit_saves_each_run_before_the_next_launch() {
    run_unit_row(None);
}

macro_rules! run_unit_rows {
    ($($name:ident => $label:literal),* $(,)?) => {$ (
        #[test]
        fn $name() { run_unit_row(Some($label)); }
    )*};
}

run_unit_rows! {
    unfinished_all_reported => "unfinished all reported",
    unfinished_retry_reported => "unfinished retry reported",
    unfinished_retry_unreported => "unfinished retry unreported",
    unfinished_short_kept => "unfinished short kept",
    unfinished_long_kept => "unfinished long kept",
    unfinished_retry_long_kept => "unfinished retry long kept",
    unfinished_retry_empty_kept => "unfinished retry empty kept",
    fatal_keeps_finished => "fatal keeps finished",
}

fn run_unit_row(selected: Option<&str>) {
    let cases = ["a", "b", "c"].map(|id| TestCase {
        id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
    });
    let started_monotonic = std::time::Instant::now();
    let run = |outcome: &str| TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic, ended_at: std::time::UNIX_EPOCH, ended_monotonic: started_monotonic, evidence: Default::default(), build_records: Default::default(),
        reason: None,
        input_gap: 0, outcome: outcome.into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None,
        untracked: Vec::new(), fault: None,
    };
    let partial = || Err(RunError::from(Ending::Partial).with_kept(vec![Some(run("fail")), None]));
    let met = MetFault::new("swift", "swift test", "wait failed", "tool-failed", std::time::Instant::now());
    let (no_temp, cause) = cjin_cases::ToolFault::no_temp_folder(std::path::Path::new("/tmp/x"), &std::io::Error::other("denied"));
    let failed_mark = |unkept| Err(RunError::from(Ending::Pending {
        message: cause.clone(), fault: None, tracer_fault: false, unkept, retry_on_change: None, reads: Vec::new(),
    }).with_fault(Some(MetFault { fault: no_temp.clone(), cause: cause.clone(), met: met.met })));
    let no_temp = no_temp.error(&cause);
    let faulted = |count| Err(RunError::from(Ending::Bounded {
        message: "time".into(), stop: StopKind::Bound,
    }).with_kept(vec![None; count]).with_fault(Some(met.clone())));
    for (label, count, script, expected) in [
        ("never started on both cases", 2, vec![Err(RunError::from(Ending::NeverStarted {
            message: "time".into(), stop: StopKind::Bound,
        }).with_fault(Some(met.clone())))], "run a,b; stop; save a:never:Bound+fault,b:never:Bound+fault"),
        ("never started on retry", 2, vec![partial(), Err(RunError::from(Ending::NeverStarted {
            message: "time".into(), stop: StopKind::Refused,
        }))], "run a,b; save a:fail; run b; stop; save b:never:Refused"),
        ("bound fault on both cases", 2, vec![faulted(2)], "run a,b; stop; save a:Bound+fault,b:Bound+fault"),
        ("bound fault on retry", 2, vec![partial(), faulted(1)], "run a,b; save a:fail; run b; stop; save b:Bound+fault"),
        ("unfinished", 3, vec![Err(RunError::from(Ending::Unfinished {
            message: "wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![Some(run("pass")), None, None]).with_fault(Some(met.clone())))], "run a,b,c; save a:pass,b:unfinished+fault,c:unfinished"),
        ("unfinished all reported", 2, vec![Err(RunError::from(Ending::Unfinished {
            message: "wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![Some(run("pass")), Some(run("pass"))]).with_fault(Some(met.clone())))], "run a,b; save a:pass+fault,b:pass"),
        ("unfinished retry reported", 3, vec![partial(), Err(RunError::from(Ending::Unfinished {
            message: "wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![Some(run("pass"))]).with_fault(Some(met.clone()))), Ok(vec![run("pass")])], "run a,b,c; save a:fail; run b; save b:pass+fault; run c; save c:pass"),
        ("unfinished retry unreported", 3, vec![partial(), Err(RunError::from(Ending::Unfinished {
            message: "wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![None]).with_fault(Some(met.clone()))), Ok(vec![run("pass")])], "run a,b,c; save a:fail; run b; save b:unfinished+fault; run c; save c:pass"),
        ("unfinished short kept", 3, vec![Err(RunError::from(Ending::Unfinished {
            message: "wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![Some(run("pass"))]).with_fault(Some(met.clone())))], "run a,b,c; save a:pass,b:unfinished+fault,c:unfinished"),
        ("unfinished long kept", 2, vec![Err(RunError::from(Ending::Unfinished {
            message: "wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![Some(run("pass")), Some(run("pass")), Some(run("fail"))]).with_fault(Some(met.clone())))], "run a,b; save a:fatal; final b:none"),
        ("unfinished retry long kept", 2, vec![partial(), Err(RunError::from(Ending::Unfinished {
            message: "wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![Some(run("pass")), Some(run("fail"))]).with_fault(Some(met.clone())))], "run a,b; save a:fail; run b; save b:fatal"),
        ("unfinished retry empty kept", 2, vec![partial(), Err(RunError::from(Ending::Unfinished {
            message: "wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![]).with_fault(Some(met.clone())))], "run a,b; save a:fail; run b; save b:unfinished+fault"),
        ("changed file", 3, vec![Err(RunError::from(Ending::Pending {
            message: "changed".into(), fault: None, tracer_fault: false, unkept: Some(Unkept::Changed("x.py".into())),
            retry_on_change: None, reads: Vec::new(),
        }))], "run a,b,c; save a:unkept:x.py,b:unkept:x.py,c:unkept:x.py"),
        ("late reports", 2, vec![Err(RunError::from(Ending::Pending {
            message: "pending".into(), fault: None, tracer_fault: false, unkept: Some(Unkept::LateReports),
            retry_on_change: None, reads: Vec::new(),
        }))], "run a,b; save a:late reports,b:late reports"),
        ("mark failed after a split", 3, vec![Ok(vec![run("pass")]), failed_mark(None)],
            "run a,b,c; save a:pass; run b,c; stop; save b:mark,c:mark"),
        ("mark failed on a retry with an edit", 3, vec![partial(), failed_mark(Some(Unkept::Changed("x.py".into())))],
            "run a,b,c; save a:fail; run b; stop; save b:unkept:x.py; final c:none"),
        ("attempt refused", 2, vec![], "run a,b; final a:none,b:none"),
        ("partial", 2, vec![partial(), Ok(vec![run("pass")])],
            "run a,b; save a:fail; run b; save b:pass"),
        ("split", 3, vec![Ok(vec![run("pass")]), Ok(vec![run("pass"), run("pass")])],
            "run a,b,c; save a:pass; run b,c; save b:pass,c:pass"),
        ("build failure", 1, vec![Err(RunError::from(Ending::Fatal("1:Cargo build failed".into())))],
            "run a; save a:fatal"),
        ("build failure on first retry", 2, vec![
            Err(RunError::from(Ending::Partial).with_kept(vec![None, None])),
            Err(RunError::from(Ending::Fatal("1:Cargo build failed".into()))),
        ], "run a,b; run a; save a:fatal; final b:none"),
        ("tool fault", 1, vec![Err(RunError::from(Ending::Fatal("4:tool fault".into())))],
            "run a; save a:fatal"),
        ("no temp folder", 1, vec![Err(RunError::from(Ending::Fatal(no_temp.clone())))],
            "run a; stop; save a:fatal"),
        ("fatal keeps finished", 3, vec![Err(RunError::from(Ending::Fatal("lost".into()))
            .with_kept(vec![Some(run("pass")), Some(run("fail")), None]))],
            "run a,b,c; save a:fatal,b:fail; final c:none"),
        ("later part fatal", 3, vec![Ok(vec![run("pass")]), Err(RunError::from(Ending::Fatal("lost".into())))],
            "run a,b,c; save a:pass; run b,c; save b:fatal; final c:none"),
        ("relearn keeps only failure", 2, vec![partial(), Ok(vec![run("fail")])],
            "run a,b; save a:fail; run b; save b:fail"),
        ("bound", 2, vec![Err(RunError::from(Ending::Bounded {
            message: "time".into(), stop: StopKind::Bound,
        }).with_kept(vec![Some(run("pass")), None]))], "run a,b; stop; save a:pass,b:Bound"),
        ("bound after every case kept", 2, vec![Err(RunError::from(Ending::Bounded {
            message: "time".into(), stop: StopKind::Bound,
        }).with_kept(vec![Some(run("pass")), Some(run("pass"))]))], "run a,b; stop; save a:pass,b:pass"),
        ("bound fault after every case kept", 2, vec![Err(RunError::from(Ending::Bounded {
            message: "time".into(), stop: StopKind::Bound,
        }).with_kept(vec![Some(run("pass")), Some(run("pass"))]).with_fault(Some(met.clone())))], "run a,b; stop; save a:pass,b:pass late"),
        ("bound fault keeps the retried run", 2, vec![partial(), Err(RunError::from(Ending::Bounded {
            message: "time".into(), stop: StopKind::Bound,
        }).with_kept(vec![Some(run("pass"))]).with_fault(Some(met.clone())))], "run a,b; save a:fail; run b; stop; save b:pass late"),
        ("refused retry", 2, vec![partial(), Err(RunError::from(Ending::Bounded {
            message: "time".into(), stop: StopKind::Refused,
        }).with_kept(vec![None]))], "run a,b; save a:fail; run b; stop; save b:Refused"),
        ("no clear result, retried alone, then pass", 2, vec![Err(RunError::unknown("a")), Ok(vec![run("pass")]), Ok(vec![run("pass")])],
            "run a,b; run a; save a:pass; run b; save b:pass"),
        ("no clear result, retried alone, then error", 2, vec![Err(RunError::unknown("a")), Ok(vec![run("error")]), Ok(vec![run("fail")])],
            "run a,b; run a; save a:error; run b; save b:fail"),
        ("pending mark keeps a middle failure", 3, vec![failed_mark(None)
            .map_err(|error| error.with_kept(vec![None, Some(run("fail")), None]))],
            "run a,b,c; stop; save a:mark,b:mark/fail,c:mark"),
        ("pending late reports keep a late failure", 3, vec![failed_mark(Some(Unkept::LateReports))
            .map_err(|error| error.with_kept(vec![None, None, Some(run("fail"))]))],
            "run a,b,c; stop; save a:late reports+fault,b:late reports+fault,c:late reports/fail+fault"),
        ("pending reasonless with a kept failure is not retried", 3, vec![Err(RunError::from(Ending::Pending {
            message: "pending".into(), fault: None, tracer_fault: false, unkept: None,
            retry_on_change: None, reads: Vec::new(),
        }).with_kept(vec![None, Some(run("fail")), None]))],
            "run a,b,c; save a:pending,b:pending/fail,c:pending"),
        ("pending retried alone keeps its failure", 2, vec![partial(), Err(RunError::from(Ending::Pending {
            message: "pending".into(), fault: None, tracer_fault: false, unkept: Some(Unkept::LateReports),
            retry_on_change: None, reads: Vec::new(),
        }).with_kept(vec![Some(run("fail"))]))], "run a,b; save a:fail; run b; save b:late reports/fail"),
        ("pending mark after a split keeps its offset", 3, vec![Ok(vec![run("pass")]), failed_mark(None)
            .map_err(|error| error.with_kept(vec![None, Some(run("fail"))]))],
            "run a,b,c; save a:pass; run b,c; stop; save b:mark,c:mark/fail"),
    ] {
        let added = (label.starts_with("unfinished ") && label != "unfinished") || label == "fatal keeps finished";
        if selected.map_or(added, |wanted| wanted != label) { continue; }
        let unit: Vec<_> = cases[..count].iter().collect();
        let events = RefCell::new(Vec::new());
        let mut script = script.into_iter();
        let reported = |kept: Vec<Option<TestRun>>| {
            assert!(kept.len() <= 1, "{label}: kept slots {}", kept.len());
            kept.into_iter().next().flatten().map_or_else(String::new, |run| format!("/{}", run.outcome))
        };
        let log = |kind: &str, batch: Batch, late: Option<MetFault>| {
            let entries = batch.into_iter().map(|(at, result)| {
                let outcome = match result {
                    Some(Err(RunError { ending: Ending::Pending { unkept: None, retry_on_change: None, .. }, kept, faults, .. }))
                        if matches!(faults.as_slice(), [m] if m.fault.reason == cjin_cases::NO_TEMP_FOLDER && m.met == met.met) =>
                        format!("mark{}", reported(kept)),
                    Some(Err(RunError { ending: Ending::Pending { message, unkept: None, .. }, kept, faults, .. }))
                        if faults.is_empty() => {
                        assert_eq!(message, "pending", "{label}");
                        format!("pending{}", reported(kept))
                    }
                    Some(Err(RunError { ending: Ending::Pending { unkept: Some(reason), .. }, kept, faults, .. })) => {
                        let reason = match reason {
                            Unkept::Changed(file) => format!("unkept:{file}"),
                            Unkept::LateReports => "late reports".into(),
                            Unkept::Lost => "lost reports".into(),
                        };
                        let context = match faults.as_slice() {
                            [m] if label.starts_with("pending ") && m.met == met.met => "+fault",
                            _ => "",
                        };
                        format!("{reason}{}{context}", reported(kept))
                    }
                    Some(Ok(run)) => match run.fault {
                        Some(fault) => {
                            assert_eq!(fault, met, "{label}");
                            format!("{}+fault", run.outcome)
                        }
                        None => run.outcome,
                    },
                    Some(Err(RunError { ending: Ending::Fatal(message), .. })) => {
                        if label == "unfinished long kept" || label == "unfinished retry long kept" {
                            assert!(message.starts_with("4:"), "{label}: {message}");
                            assert_eq!(message.lines().last(), Some(cjin_cases::ToolFault::internal().line().as_str()), "{label}: {message}");
                            let first = message.lines().next().unwrap();
                            assert!(first.contains(&unit[at].id), "{label}: {message}");
                            if label == "unfinished retry long kept" {
                                assert!(first.contains("1 test"), "{label}: {message}");
                                assert!(!first.contains("1 tests"), "{label}: {message}");
                            } else {
                                assert!(first.contains("2 tests"), "{label}: {message}");
                            }
                        }
                        "fatal".into()
                    },
                    Some(Err(RunError { ending: Ending::Bounded { stop, .. }, kept, faults, .. })) if kept.is_empty() => match faults.into_iter().next() {
                        Some(fault) => {
                            assert_eq!(fault, met, "{label}");
                            format!("{stop:?}+fault")
                        }
                        None => format!("{stop:?}"),
                    },
                    Some(Err(RunError { ending: Ending::NeverStarted { stop, .. }, faults, .. })) => match faults.into_iter().next() {
                        Some(fault) => {
                            assert_eq!(fault, met, "{label}");
                            format!("never:{stop:?}+fault")
                        }
                        None => format!("never:{stop:?}"),
                    },
                    Some(Err(RunError { ending: Ending::Unfinished { message }, kept, faults, .. })) => {
                        assert_eq!(message, "wait failed: no result; the next call runs it", "{label}");
                        assert!(kept.is_empty(), "{label}");
                        match faults.into_iter().next() {
                            Some(fault) => { assert_eq!(fault, met, "{label}"); "unfinished+fault".into() },
                            None => "unfinished".into(),
                        }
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
