// codechi:test rit
use super::*;
use std::process::Command;

#[test]
fn pytest_tool_versions_follow_a_run() {
    let python = Command::new(crate::fixture::PYTHON).arg("-V").output().unwrap();
    assert!(python.status.success());
    let python = String::from_utf8(python.stdout).unwrap();
    let pytest = Command::new(crate::fixture::PYTHON).args(["-m", "pytest", "--version"]).output().unwrap();
    assert!(pytest.status.success());
    let pytest = String::from_utf8(pytest.stdout).unwrap();
    let expected = [("python", python.trim().strip_prefix("Python ").unwrap()), ("pytest", pytest.trim().strip_prefix("pytest ").unwrap())];
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), "def test_one():\n    assert 1 + 1 == 2\n").unwrap();
        let config = &ctx.config.runners[0];
        let runner = Pytest::new(ctx);
        let case = TestCase::parse(ID, config).unwrap();
        crate::versions::check_versions(&runner, config, || assert_passed(&runner.run(&case).unwrap()), Some(&expected));
    });
}
