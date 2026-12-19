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

struct WithScans(Fake);

impl cjin_tracer::Tracer for WithScans {
    fn trace(&self, program: &str, args: &[String], cwd: &std::path::Path, keep: &[String], env: &[(String, String)],
        limit: std::time::Duration, tools: Option<&std::path::Path>) -> Traced {
        let mut trace = self.0.trace(program, args, cwd, keep, env, limit, tools);
        if args[2] != "--collect-only" && !trace.unseen.iter().any(|cause| cause == START) {
            std::fs::write(&args[2], b"P{\"sample/test_a.py::test_one\":[\"pass\",\"\",1,[]]}\0done\0").unwrap();
            trace.code = Some(0);
            trace.output = "1 passed in 0.01s".into();
        }
        trace
    }
}

#[test]
fn pytest_lists_and_runs_one_node() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/test_a.py"), "def test_one():\n    assert 1 + 1 == 2\n").unwrap();
        let config = &ctx.config.runners[0];
        let platform = ctx.evaluator.now(cjin_rows::DECL, "platform");
        let result = check(&Pytest::new(ctx), config, ID, &[], &[], &platform);
        assert!(result.output.contains("1 passed"));
        let listing = Traced {
            code: Some(0),
            output: "warning::not_a_node\nCJIN_NODE sample/test_a.py::test_one\nCJIN_COUNT 1\n".into(),
            unseen: vec!["/usr/bin/ssh-keygen (cannot prepare traced copy: code signature has entitlements) (Protected)".into()],
            ..Default::default()
        };
        let tracer = WithScans(Fake::new([listing, unseen(UNSEEN), unseen(LOST), unseen(START)]));
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        assert_eq!(runner.list(config, "sample").unwrap().tests, [ID]);
        assert_eq!(runner.protected(), ["/usr/bin/ssh-keygen"]);
        let case = TestCase::parse(ID, config).unwrap();
        for _ in [UNSEEN, LOST] {
            assert_passed(&runner.run(&case).unwrap());
        }
        check_fault(&runner, config, ID, START);
        assert_eq!(runner.tracer_faults(), [(LOST.into(), vec![ID.into()]), (UNSEEN.into(), vec![ID.into()])]);
        let calls = tracer.0.calls.lock().unwrap();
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
fn incomplete_collection_never_replaces_an_inventory() {
    fixture("pytest", &[], |ctx| {
        for output in ["CJIN_NODE sample/test_a.py::test_one\n", "CJIN_COUNT 10000\n"] {
            let tracer = Fake::new([Traced { code: Some(0), output: output.into(), ..Default::default() }]);
            let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
            assert!(matches!(runner.list(&ctx.config.runners[0], "sample"), Err(cjin_runner::ListingError::Pending { message, tracer_fault: true, .. }) if message.starts_with("incomplete")));
        }
    });
}

fn passing(ctx: Execution, id: &str) -> TestRun {
    let case = TestCase::parse(id, &ctx.config.runners[0]).unwrap();
    let result = Pytest::new(ctx).run(&case).unwrap();
    assert_passed(&result);
    result
}
