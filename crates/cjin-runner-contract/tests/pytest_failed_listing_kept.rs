// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_pytest::Pytest;
use cjin_tracer::{StartFault, Traced};
use std::{collections::BTreeSet, time::Instant};
use tracer_fake::{settle, Fake};

#[derive(Debug)]
enum Expected {
    Kept(&'static str),
    Fatal(&'static str),
    Changed(&'static str),
}

#[test]
fn failed_pytest_listing_is_kept_only_with_reliable_reads() {
    use Expected::{Changed, Fatal, Kept};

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
        let cases = [
            ("kept", exit(), false, Kept(message)),
            ("incomplete", Traced { code: Some(0), output: "CJIN_COUNT 10000\n".into(), ..exit() },
                false, Kept("1:incomplete pytest listing for sample.")),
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
                false, Fatal(message)),
            ("lost events", exit(), true,
                Changed("the worktree (a file event was lost) changed while sample's listing was built; sample is not listed, and how many tests are left is not yet known.")),
        ];
        let mut failures = Vec::new();
        for (name, run, lost, expected) in cases {
            let tracer = Fake::new([run]);
            let runner = Pytest::new(Execution {
                tracer: &tracer,
                events: if lost { Some(&|_| (BTreeSet::new(), true)) } else { None },
                ..ctx
            });
            let error = runner.list(&ctx.config.runners[0], "sample").err();
            if name == "missed program" {
                assert_eq!(runner.notes(), ["the tracer could not see python3 (TracerCannotStart: x) while listing sample."], "{name}");
            }
            match (&expected, &error) {
                (Kept(want), Some(ListingError::Failed { message, reads }))
                    if message == *want && reads.iter().any(|row| row.kind == cjin_rows::WT && row.name == "sample/conftest.py") => {}
                (Fatal(want), Some(ListingError::Fatal(message))) if message == *want => {}
                (Changed(want), Some(ListingError::Pending { message, changed: Some(_), .. })) if message == *want => {}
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
                Some(ListingError::Pending { message, fault: Some(met), stop: None, changed: None, tracer_fault: false, .. })
                    if *message == cause && met.cause == cause && met.fault.reason == reason => {}
                _ => failures.push(format!("{name}: expected a {reason} fault with {cause:?}, got {error:?}")),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}
