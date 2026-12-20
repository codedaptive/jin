// codechi:test rit
mod imports;
mod listings;
mod cache;
mod scans;
mod results;
mod k13;
use super::*;
use cjin_runner_pytest::Pytest;
use tracer_fake::Fake;

pub(super) const PYTHON: &str = crate::fixture::PYTHON;
pub(super) const ID: &str = "r:sample/test_a.py::test_one";

#[test]
fn pytest_lists_and_runs_one_node() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/test_a.py"), "def test_one():\n    assert 1 + 1 == 2\n").unwrap();
        let config = &ctx.config.runners[0];
        let platform = ctx.evaluator.now(cjin_rows::DECL, "platform");
        let result = check(&Pytest::new(ctx), config, ID, &[], &[], &platform);
        assert!(result.output.contains("1 passed"));
    });
}

#[test]
fn pytest_keeps_results_and_reports_tracer_faults() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let top = ctx.evaluator.top();
        let config = &ctx.config.runners[0];
        let listing = Traced {
            code: Some(0),
            output: "warning::not_a_node\nCJIN_NODE sample/test_a.py::test_one\nCJIN_COUNT 1\n".into(),
            ..unseen(("/usr/bin/ssh-keygen", UnseenWhy::Protected))
        };
        let tracer = Fake::new([listing, unseen(UNSEEN), unseen(LOST), unseen(START)]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        assert_eq!(runner.list(config, "sample").unwrap().tests, [ID]);
        assert_eq!(runner.unseen_programs(), [UnseenProgram {
            program: "/usr/bin/ssh-keygen".into(), reason: UnseenWhy::Protected,
            met: Met::Listing { root: "sample".into() },
        }]);
        for cause in [UNSEEN, LOST, START] {
            check_fault(&runner, config, ID, cause.clone());
            assert_running(&runner.unseen_programs(), ID, cause);
        }
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls.len(), 4);
        for call in calls.iter() {
            assert_eq!(call.program, PYTHON);
            assert_eq!(&call.cwd, top);
            assert_eq!(
                call.env,
                [
                    ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
                    ("PYTHONPYCACHEPREFIX".into(), ctx.state.join("pycache").display().to_string()),
                ]
            );
        }
        assert_eq!(&calls[0].args[2..], ["--collect-only", "--rootdir=.", "-q", "-p", "no:cacheprovider", "sample"]);
        assert_eq!(calls[1].args[0], "-c");
        assert!(calls[1].args[1].contains("pytest.main("));
        assert_eq!(calls[1].args[3], "none,none");
        assert_eq!(calls[1].args[4], format!("{}.nodes", calls[1].args[2]));
        assert_eq!(&calls[1].args[5..], ["-p", "no:cacheprovider", "--rootdir=.", "-q", "sample/test_a.py"]);
    });
}

#[test]
fn listing_keeps_distinct_programs_in_first_seen_order() {
    fixture("pytest", &[], |ctx| {
        let tracer = Fake::new([Traced {
            code: Some(0), output: "CJIN_NODE sample/test_a.py::test_one\nCJIN_COUNT 1\n".into(),
            unseen: vec![
                Unseen { program: "reader".into(), why: UnseenWhy::NotInjected },
                Unseen { program: "child".into(), why: UnseenWhy::ReadLost },
                Unseen { program: "reader".into(), why: UnseenWhy::NotInjected },
            ],
            ..Default::default()
        }]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        runner.list(&ctx.config.runners[0], "sample").unwrap();
        let met = Met::Listing { root: "sample".into() };
        assert_eq!(runner.unseen_programs(), [
            UnseenProgram { program: "reader".into(), reason: UnseenWhy::NotInjected, met: met.clone() },
            UnseenProgram { program: "child".into(), reason: UnseenWhy::ReadLost, met },
        ]);
    });
}

#[test]
fn bare_test_modules_with_the_same_name_collect_separately() {
    let paths = ["sample/test_a.py", "sample/nested/test_a.py", "sample/pytest.ini"];
    fixture("pytest", &paths, |ctx| {
        let top = ctx.evaluator.top();
        std::fs::create_dir(top.join("sample/nested")).unwrap();
        std::fs::write(top.join(paths[2]), "[pytest]\n").unwrap();
        for (path, name) in paths.iter().zip(["one", "two"]) {
            std::fs::write(top.join(path), format!("def test_{name}(): pass")).unwrap();
        }
        let mut result = Pytest::new(ctx).list(&ctx.config.runners[0], "sample").unwrap();
        result.tests.sort();
        assert_eq!(result.tests, ["r:sample/nested/test_a.py::test_two", ID]);
    });
}

#[test]
fn incomplete_or_failed_listings_are_not_tracer_faults() {
    fixture("pytest", &[], |ctx| {
        for (code, output, prefix) in [
            (0, "CJIN_NODE sample/test_a.py::test_one\n", "incomplete"),
            (0, "CJIN_COUNT 10000\n", "incomplete"),
            (1, "collection failed\n", "Listing"),
        ] {
            let tracer = Fake::new([Traced { code: Some(code), output: output.into(), ..Default::default() }]);
            let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
            assert!(matches!(runner.list(&ctx.config.runners[0], "sample"), Err(cjin_runner::ListingError::Pending { message, tracer_fault: false, .. }) if message.starts_with(prefix)));
        }
    });
}

#[test]
fn listing_keeps_inventory_and_reports_tracer_fault() {
    fixture("pytest", &[], |ctx| {
        let tracer = Fake::new([Traced {
            code: Some(0), output: "CJIN_NODE sample/test_a.py::test_one\nCJIN_COUNT 1\n".into(),
            ..unseen(LOST)
        }]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        assert_eq!(runner.list(&ctx.config.runners[0], "sample").unwrap().tests, [ID]);
        assert!(runner.notes().is_empty());
        assert_eq!(runner.unseen_programs(), [UnseenProgram {
            program: "child".into(), reason: UnseenWhy::ReadLost,
            met: Met::Listing { root: "sample".into() },
        }]);
    });
}

fn passing(ctx: Execution, id: &str) -> TestRun {
    let case = TestCase::parse(id, &ctx.config.runners[0]).unwrap();
    let result = Pytest::new(ctx).run(&case).unwrap();
    assert_passed(&result);
    result
}
