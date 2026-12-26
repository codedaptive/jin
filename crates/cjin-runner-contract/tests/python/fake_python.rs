#[path = "fixture.rs"]
mod fixture;

use cjin_cases::TestCase;
use cjin_execution::Execution;
use std::fs;
use std::os::unix::fs::PermissionsExt;

pub(crate) fn fake_python(check: impl FnOnce(Execution, [&TestCase; 2], &dyn Fn() -> String)) {
    fixture::fixture("pytest", &["sample/test_a.py"], |ctx| {
        let top = ctx.evaluator.top();
        fs::write(top.join("sample/test_a.py"), "def test_one(): pass\n\ndef test_two(): pass\n").unwrap();
        fs::create_dir_all(ctx.state).unwrap();
        let log = ctx.state.join("calls.log");
        let program = ctx.state.join("fake-python");
        fs::write(&program, format!("#!/bin/sh\necho launched >> '{}'\n", log.display())).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        tracer_fake::settle(top, Some(ctx.state));
        let mut config = fixture::config("pytest");
        config.runners[0].program = Some(program.to_string_lossy().into_owned());
        let [one, two] = ["test_one", "test_two"].map(|name| {
            TestCase::parse(&format!("r:sample/test_a.py::{name}"), &config.runners[0]).unwrap()
        });
        check(Execution { config: &config, ..ctx }, [&one, &two], &|| fs::read_to_string(&log).unwrap_or_default());
    });
}
