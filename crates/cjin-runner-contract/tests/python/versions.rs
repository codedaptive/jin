// codechi:test rit
use super::*;
use std::path::Path;
use std::process::Command;

fn reported(args: &[&str], prefix: &str) -> String {
    let output = Command::new(PYTHON).args(args).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap().trim().strip_prefix(prefix).unwrap().to_owned()
}

#[test]
fn a_pytest_run_records_the_python_and_pytest_of_its_root() {
    let python = reported(&["-V"], "Python ");
    let pytest = reported(&["-m", "pytest", "--version"], "pytest ");
    let expected = [("python", python.as_str()), ("pytest", pytest.as_str())];
    for root in ["sample", "."] {
        fixture("pytest", &["sample/test_a.py"], |ctx| {
            std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), "def test_one():\n    assert 1 + 1 == 2\n").unwrap();
            tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
            let mut jin = ctx.config.clone();
            jin.runners[0].roots = vec![root.into()];
            let config = &jin.runners[0];
            let runner = Pytest::new(Execution { config: &jin, ..ctx });
            let case = TestCase::parse(ID, config).unwrap();
            assert_eq!(runner.root_of(config, &case).as_deref(), Some(root), "{root}");
            crate::versions::check_versions(
                &runner, config, Path::new(root), || assert_passed(&runner.run(&case).unwrap()), Some(&expected),
            );
        });
    }
}
