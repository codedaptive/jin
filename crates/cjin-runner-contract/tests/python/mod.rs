use super::*;
use cjin_runner_pytest::Pytest;
use tracer_fake::Fake;

pub(super) const PYTHON: &str = if cfg!(target_os = "macos") { "/opt/homebrew/bin/python3" } else { "python3" };
pub(super) const ID: &str = "r:sample/test_a.py::test_one";

#[test]
fn pytest_lists_and_runs_one_node() {
    fixture("pytest", |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("sample/test_a.py"), "def test_one():\n    assert 1 + 1 == 2\n").unwrap();
        let config = &ctx.config.runners[0];
        let version = ctx.evaluator.now(DECL, &format!("version:{PYTHON} --version"));
        assert!(version.hash.starts_with("Python 3."), "{version:?}");
        let result = check(&Pytest(ctx), config, ID, &[], &[], &version);
        assert!(result.output.contains("1 passed"));
        let listing = Traced { code: Some(0), output: "sample/test_a.py::test_one\n".into(), ..Default::default() };
        let tracer = Fake::new([listing, unseen()]);
        let runner = Pytest(Execution { tracer: &tracer, ..ctx });
        assert_eq!(runner.list(config, "sample").unwrap().tests, [ID]);
        check_refusal(&runner, config, ID);
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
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
        assert_eq!(calls[0].args, ["-m", "pytest", "--collect-only", "-q", "-p", "no:cacheprovider", "sample"]);
        assert_eq!(calls[1].args[0], "-c");
        assert!(calls[1].args[1].contains("pytest.main("));
        assert_eq!(&calls[1].args[3..], ["-p", "no:cacheprovider", "-q", "sample/test_a.py::test_one"]);
    });
}

#[test]
fn framework_scans_keep_shadow_candidates_and_user_listings() {
    use cjin_rows::{LIST, STAT};
    let executable = std::env::current_exe().unwrap();
    let tmp = tempfile::tempdir_in(executable.parent().unwrap()).unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("sample")).unwrap();
    std::fs::write(top.join("value.py"), "N = 1").unwrap();
    std::fs::write(top.join("pytest.ini"), "[pytest]\n").unwrap();
    std::fs::write(top.join("sample/test_a.py"), r#"import os
from value import N
def test_one(): assert N
def test_names(): assert os.listdir("sample")
"#).unwrap();
    std::fs::write(top.join("sample/test_other.py"), "def test_other(): pass").unwrap();
    let tracked = ["sample/test_other.py".into(), "value.py".into(), "pytest.ini".into(), "sample/test_a.py".into()].into();
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let cfg = config("pytest");
    let runner = Pytest(Execution {
        config: &cfg, tracked: &tracked, evaluator: &evaluator, state: &state,
        tracer: &Procio, tools: None, events: None,
    });
    let rows = |id: &str| {
        let result = runner.run(&TestCase::parse(id, &cfg.runners[0]).unwrap()).unwrap();
        assert_eq!(result.refused, None, "{}", result.output);
        assert_eq!(result.outcome, "pass", "{}", result.output);
        result.rows
    };
    let inputs = rows(ID);
    assert!(!inputs.iter().any(|r| r.kind == LIST && r.name == "sample"));
    assert!(!inputs.iter().any(|r| r.name == "sample/test_other.py"));
    assert!(inputs.contains(&Row::new(STAT, "sample/value.py", "-")));
    assert!(rows("r:sample/test_a.py::test_names").iter().any(|r| r.kind == LIST && r.name == "sample"));
}
