use super::*;

/// Stop Python before the runner's finally block can finish the record.
fn interrupted(body: &str) -> String {
    let mut error = None;
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let test = format!("import os, sys\ndef test_one():\n    {body}\n    os._exit(0)");
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        error = Pytest(ctx).run(&case).err();
    });
    match error {
        Some(RunError::Pending { message, tracer_fault: true, tree_changed: false, .. }) => message,
        other => panic!("expected a local trace fault, got {other:?}"),
    }
}

#[test]
fn missing_scans_are_a_tracer_fault() {
    assert!(interrupted("pass").contains("cannot read pytest scans"));
}

#[test]
fn truncated_scans_are_a_tracer_fault() {
    let body = r#"from __main__ import write_scans
    path = sys.orig_argv[3]
    write_scans(path, probes=['/missing.py'])
    os.truncate(path, os.path.getsize(path) - 1)"#;
    assert!(interrupted(body).contains("incomplete pytest scans"));
}

#[test]
fn unregistered_modules_cannot_bridge_to_a_registered_file() {
    fixture("pytest", &["sample/test_a.py", "leaf.py"], |ctx| {
        let test = r#"import sys, types
def test_one():
    fake = types.ModuleType('bridge')
    fake.__file__ = 'bridge.py'
    sys.modules['bridge'] = fake
    import bridge
    exec('import leaf', vars(bridge))
"#;
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        std::fs::write(ctx.evaluator.top().join("leaf.py"), "").unwrap();
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        let result = Pytest(ctx).run(&case).unwrap();
        assert_eq!(result.outcome, "pass", "{}", result.output);
        assert!(result.imports.is_empty(), "{:?}", result.imports);
    });
}

#[test]
fn tracked_virtualenv_and_declared_outside_modules_never_count() {
    let files = ["sample/test_a.py", "local/env/lib/third.py", "vendor/other.py"];
    fixture("pytest", &files, |ctx| {
        let top = ctx.evaluator.top();
        std::fs::create_dir_all(top.join("local/env/lib")).unwrap();
        std::fs::create_dir(top.join("vendor")).unwrap();
        std::fs::write(top.join("local/env/pyvenv.cfg"), "home = /python").unwrap();
        for file in &files[1..] {
            std::fs::write(top.join(file), "").unwrap();
        }
        let test = "import sys\nsys.path[:0] = ['local/env/lib', 'vendor']\ndef test_one(): import third, other";
        std::fs::write(top.join(files[0]), test).unwrap();
        let mut config = ctx.config.clone();
        config.outside.push("vendor".into());
        let case = TestCase::parse(ID, &config.runners[0]).unwrap();
        let result = Pytest(Execution { config: &config, ..ctx }).run(&case).unwrap();
        assert_eq!(result.outcome, "pass", "{}", result.output);
        for file in &files[1..] {
            assert!(result.rows.iter().any(|r| r.kind == cjin_rows::WT && r.name == *file));
        }
        assert!(result.imports.is_empty(), "{:?}", result.imports);
    });
}
