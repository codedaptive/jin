// codechi:test rit
mod imports;
mod interpreters;
mod listings;
mod cache;
mod scans;
mod past_its_own_limit;
mod results;
mod k13;
mod versions;
use super::*;
use cjin_runner_pytest::Pytest;
use tracer_fake::Fake;

pub(super) const PYTHON: &str = crate::fixture::PYTHON;
pub(super) const ID: &str = "r:sample/test_a.py::test_one";

#[test]
fn uncollected_builds_from() {
    fixture("pytest", &[], |ctx| {
        let runner = Pytest::new(ctx);
        assert_eq!(Runner::uncollected_builds_from(&runner, "sample", "sample/test_a.py", "sample/code.py"), cjin_runner::UncollectedBuild::Alone);
    });
}

#[test]
fn pytest_lists_and_runs_one_node() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/test_a.py"), "def test_one():\n    assert 1 + 1 == 2\n").unwrap();
        tracer_fake::settle(top, Some(ctx.state));
        let config = &ctx.config.runners[0];
        let platform = ctx.evaluator.now(cjin_rows::DECL, "platform");
        let runner = Pytest::new(ctx);
        let result = check(&runner, config, ID, &[], &[], &platform);
        assert!(result.output.contains("1 passed"));
        assert!(!runner.notes().iter().any(|note| note.contains("(inputs not known)")));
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
            unseen: vec!["/usr/bin/ssh-keygen (cannot prepare traced copy: code signature has entitlements) (Protected)".into()],
            ..Default::default()
        };
        let tracer = Fake::new([listing, unseen(UNSEEN), unseen(LOST), unseen(START)]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        assert_eq!(runner.list(config, "sample").unwrap().tests, [ID]);
        assert_eq!(runner.protected(), ["/usr/bin/ssh-keygen"]);
        for cause in [UNSEEN, LOST, START] {
            check_fault(&runner, config, ID, cause);
            assert_fault_note(&runner.notes(), ID, cause);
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
            let script = std::path::Path::new(&call.args[0]);
            assert_eq!(script.parent(), Some(ctx.state));
            assert_eq!(script.extension().unwrap(), "script");
            assert!(!script.exists());
        }
        assert_eq!(&calls[0].args[1..], ["--collect-only", "--rootdir=.", "-q", "-p", "no:cacheprovider", "sample"]);
        let args = &calls[1].args;
        assert_eq!(args[2], "none,none");
        assert_eq!(args[3], format!("{}.nodes", args[1]));
        assert_eq!(&args[4..], ["-p", "no:cacheprovider", "--rootdir=.", "-q", "sample/test_a.py"]);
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
        tracer_fake::settle(top, Some(ctx.state));
        let mut result = Pytest::new(ctx).list(&ctx.config.runners[0], "sample").unwrap();
        result.tests.sort();
        assert_eq!(result.tests, ["r:sample/nested/test_a.py::test_two", ID]);
    });
}

#[test]
fn incomplete_or_failed_listings_are_not_tracer_faults() {
    use cjin_runner::ListingError;
    #[derive(Debug)]
    enum Expected {
        Pending(&'static str),
        Fatal(&'static str),
    }
    fixture("pytest", &[], |ctx| {
        let mut failures = Vec::new();
        for (name, code, output, expected) in [
            ("missing count", 0, "CJIN_NODE sample/test_a.py::test_one\n", Expected::Pending("listing-incomplete")),
            ("wrong count", 0, "CJIN_COUNT 10000\n", Expected::Pending("listing-incomplete")),
            ("failed exit", 1, "collection failed\n", Expected::Fatal("1:Listing")),
        ] {
            let tracer = Fake::new([Traced { code: Some(code), output: output.into(), ..Default::default() }]);
            let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
            let error = runner.list(&ctx.config.runners[0], "sample").err();
            match (&expected, &error) {
                (Expected::Pending(reason), Some(ListingError::Pending {
                    fault: Some(met), tracer_fault: false, stop: None, changed: None, ..
                })) if met.fault.reason == *reason => {}
                (Expected::Fatal(prefix), Some(ListingError::Fatal(message))) if message.starts_with(*prefix) => {}
                _ => failures.push(format!("{name}: expected {expected:?}, got {error:?}")),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}

#[test]
fn listing_keeps_inventory_and_reports_tracer_fault() {
    fixture("pytest", &[], |ctx| {
        let tracer = Fake::new([Traced {
            code: Some(0), output: "CJIN_NODE sample/test_a.py::test_one\nCJIN_COUNT 1\n".into(),
            unseen: vec![LOST.into()], ..Default::default()
        }]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        assert_eq!(runner.list(&ctx.config.runners[0], "sample").unwrap().tests, [ID]);
        let notes = runner.notes();
        assert_eq!(notes.len(), 1);
        assert_fault_note(&notes, "sample", LOST);
    });
}

fn passing(ctx: Execution, id: &str) -> TestRun {
    std::fs::create_dir_all(ctx.state).unwrap();
    tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
    let case = TestCase::parse(id, &ctx.config.runners[0]).unwrap();
    let result = Pytest::new(ctx).run(&case).unwrap();
    assert_passed(&result);
    result
}
