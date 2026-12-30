// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;
#[path = "../../cjin-execution/tests/support/legacy_watcher.rs"]
mod legacy_watcher;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_pytest::Pytest;
use cjin_tracer::{StartFault, Traced};
use std::{collections::BTreeSet, time::Instant};
use tracer_fake::{settle, Fake};

#[test]
fn successful_pytest_listing_keeps_trace_evidence() {
    fixture::fixture("pytest", &[], |ctx| {
        let created = ctx.evaluator.top().join("sample/collection.log");
        let tracer = Fake::new([Traced {
            code: Some(0),
            output: "CJIN_NODE sample/test_ok.py::test_ok\nCJIN_COUNT 1\n".into(),
            created: [created.clone()].into(),
            ..Default::default()
        }]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        let listing = runner.list(&ctx.config.runners[0], "sample").unwrap();
        assert_eq!(listing.evidence.created, BTreeSet::from([created]));
    });
}

#[derive(Debug)]
enum Expected {
    Kept(&'static str),
    Fatal(&'static str),
    Changed(&'static str),
    ListingIncomplete(&'static str),
}

#[test]
fn failed_pytest_listing_is_kept_only_with_reliable_reads() {
    use Expected::{Changed, Fatal, Kept, ListingIncomplete};

    fixture::fixture("pytest", &["sample/conftest.py"], |ctx| {
        let top = ctx.evaluator.top();
        for file in ["sample/conftest.py", "sample/local_helper.py"] {
            std::fs::write(top.join(file), "X = 1\n").unwrap();
        }
        settle(top, Some(ctx.state));
        let exit = || Traced {
            code: Some(1),
            output: "collection failed\n".into(),
            reads: BTreeSet::from([top.join("sample/conftest.py")]),
            ..Default::default()
        };
        let message = "1:Listing sample failed (exit 1): collection failed\ncollection failed";
        let short = "the listing named 0 tests, and pytest counted 10000";
        let cases = [
            ("kept", exit(), false, Kept(message)),
            ("failed exit with unreadable uncollected", Traced {
                output: "CJIN_UNCOLLECTED not-json\ncollection failed\n".into(), ..exit()
            }, false, Kept("1:Listing sample failed (exit 1): collection failed\nCJIN_UNCOLLECTED not-json\ncollection failed")),
            ("failed exit with unreadable env", Traced {
                output: "CJIN_ENV not-json\ncollection failed\n".into(), ..exit()
            }, false, Fatal("1:Listing sample failed (exit 1): collection failed\nCJIN_ENV not-json\ncollection failed")),
            ("failed exit with unreadable env shows pytest's errors", Traced {
                output: "CJIN_ENV not-json\nE   ModuleNotFoundError: No module named 'missing'\nERROR sample/test_a.py\n1 error in 0.01s\n".into(), ..exit()
            }, false, Fatal("1:Listing sample failed (exit 1): 1 error in 0.01s\nCJIN_ENV not-json\nE   ModuleNotFoundError: No module named 'missing'\nERROR sample/test_a.py\n1 error in 0.01s")),
            ("exit 2 with unreadable uncollected", Traced {
                code: Some(2), output: "CJIN_UNCOLLECTED not-json\ncollection failed\n".into(), ..exit()
            }, false, Kept("1:Listing sample failed (exit 2): collection failed\nCJIN_UNCOLLECTED not-json\ncollection failed")),
            ("incomplete", Traced { code: Some(0), output: "CJIN_COUNT 10000\n".into(), ..exit() },
                false, ListingIncomplete(short)),
            ("incomplete with untracked read", Traced {
                code: Some(0), output: "CJIN_COUNT 10000\n".into(),
                reads: BTreeSet::from([top.join("sample/local_helper.py")]), ..exit()
            }, false, ListingIncomplete(short)),
            ("incomplete with no reads", Traced {
                code: Some(0), output: "CJIN_COUNT 10000\n".into(), reads: BTreeSet::new(), ..exit()
            }, false, ListingIncomplete(short)),
            ("incomplete with missed program", Traced {
                code: Some(0), output: "CJIN_COUNT 10000\n".into(),
                unseen: vec!["python3 (TracerCannotStart: x)".into()], ..exit()
            }, false, ListingIncomplete(short)),
            ("missing count", Traced {
                code: Some(0), output: "CJIN_NODE sample/test_a.py::test_one\n".into(), ..exit()
            }, false, ListingIncomplete("the listing wrote no CJIN_COUNT line")),
            ("count no number", Traced {
                code: Some(0), output: "CJIN_COUNT many\n".into(), ..exit()
            }, false, ListingIncomplete("the listing's CJIN_COUNT is no number: many")),
            ("unreadable uncollected", Traced {
                code: Some(0), output: "CJIN_UNCOLLECTED not-json\nCJIN_COUNT 0\n".into(), ..exit()
            }, false, ListingIncomplete("the listing's CJIN_UNCOLLECTED line cannot be read")),
            ("unreadable env", Traced {
                code: Some(0), output: "CJIN_ENV not-json\nCJIN_COUNT 0\n".into(), ..exit()
            }, false, ListingIncomplete("the listing's CJIN_ENV line cannot be read")),
            ("signal", Traced { code: None, signal: Some(9), ..exit() },
                false, Fatal("1:Listing sample failed (signal SIGKILL): collection failed\ncollection failed")),
            ("untracked", Traced { reads: BTreeSet::from([top.join("sample/local_helper.py")]), ..exit() },
                false, Fatal("1:Listing sample failed (exit 1): collection failed\ncollection failed\nsample/local_helper.py was read by the pytest collection, and git does not track it.")),
            ("no reads", Traced { reads: BTreeSet::new(), ..exit() }, false, Fatal(message)),
            ("interpreter only", Traced { reads: BTreeSet::new(),
                programs: [(top.parent().unwrap().join("python3"), "hash".into())].into_iter().collect(), ..exit() },
                false, Fatal(message)),
            ("missed program", Traced { unseen: vec!["python3 (TracerCannotStart: x)".into()], ..exit() },
                false, Fatal(message)),
            ("protected program", Traced { unseen: vec!["/usr/libexec/helper (Protected)".into()], ..exit() },
                false, Kept(message)),
            ("trace forbidden", Traced { unseen: vec!["/usr/bin/python3 (TraceForbidden)".into()], ..exit() },
                false, Fatal(message)),
            ("lost events", exit(), true,
                Changed("the worktree (a file event was lost) changed while sample's listing was built; sample is not listed, and how many tests are left is not yet known.")),
            ("incomplete with changed read", Traced { code: Some(0), output: "CJIN_COUNT 10000\n".into(), ..exit() },
                false, Changed("sample/conftest.py changed while sample's listing was built; sample is not listed, and how many tests are left is not yet known.")),
        ];
        let mut failures = Vec::new();
        for (name, run, lost, expected) in cases {
            let tracer = Fake::new([run]);
            let changed = (name == "incomplete with changed read").then_some("sample/conftest.py");
            let events = |_| {
                if let Some(file) = changed {
                    std::fs::write(top.join(file), "X = 2\n").unwrap();
                }
                cjin_rows::WatchedChanges { written: changed.into_iter().map(str::to_owned).collect(), lost, ..Default::default() }
            };
            let watcher = legacy_watcher::LegacyWatcher(&events);
            let runner = Pytest::new(Execution {
                tracer: &tracer,
                events: if lost || changed.is_some() { Some(&watcher) } else { None },
                ..ctx
            });
            let error = runner.list(&ctx.config.runners[0], "sample").err();
            if name == "missed program" || name == "incomplete with missed program" {
                let notes = runner.notes();
                if notes != ["the tracer could not see python3 (TracerCannotStart: x) while listing sample."] {
                    failures.push(format!("{name}: unexpected notes {notes:?}"));
                }
            }
            match (&expected, &error) {
                (Kept(want), Some(ListingError::Failed { message, reads }))
                    if message == *want && reads.iter().any(|row| row.kind == cjin_rows::WT && row.name == "sample/conftest.py") => {}
                (Fatal(want), Some(ListingError::Fatal(message))) if message == *want => {}
                (Changed(want), Some(ListingError::Pending { message, unkept: Some(cjin_runner::Unkept::Changed(_)), .. })) if message == *want => {}
                (ListingIncomplete(why), Some(ListingError::Pending {
                    message, faults, stop: None, unkept: None, tracer_reason: None, tests,
                })) if {
                    let python = fixture::PYTHON;
                    let cause = format!("{python}: {python} --collect-only sample: {why}");
                    matches!(faults.as_slice(), [met] if message == &met.cause && met.cause == cause && tests.is_empty()
                        && met.fault == cjin_cases::ToolFault::listing_incomplete())
                } => {}
                _ => failures.push(format!("{name}: expected {expected:?}, got {error:?}")),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}

#[test]
fn pytest_listing_without_an_exit_or_a_signal_is_a_tool_fault() {
    fixture::fixture("pytest", &["sample/conftest.py"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/conftest.py"), "X = 1\n").unwrap();
        settle(top, Some(ctx.state));
        let unended = |why: &str, fault| Traced {
            code: None,
            why: why.into(),
            fault,
            output: "collection failed\n".into(),
            reads: BTreeSet::from([top.join("sample/conftest.py")]),
            ..Default::default()
        };
        let start = StartFault { reason: "tracer-cannot-start".into(), cause: "could not start".into(), met: Instant::now() };
        let cases = [
            ("hung", unended("it stopped answering", None), "internal", "it stopped answering"),
            ("start fault", unended("python3 could not start: x", Some(start)), "tracer-cannot-start", "could not start"),
        ];
        let python = fixture::PYTHON;
        let mut failures = Vec::new();
        for (name, run, reason, why) in cases {
            let tracer = Fake::new([run]);
            let error = Pytest::new(Execution { tracer: &tracer, ..ctx }).list(&ctx.config.runners[0], "sample").err();
            let cause = format!("{python}: {python} --collect-only sample: {why}");
            match &error {
                Some(ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. })
                    if *message == cause && matches!(faults.as_slice(), [met] if met.cause == cause && met.fault.reason == reason) => {}
                _ => failures.push(format!("{name}: expected a {reason} fault with {cause:?}, got {error:?}")),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}
