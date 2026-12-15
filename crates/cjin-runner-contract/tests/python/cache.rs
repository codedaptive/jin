use super::*;

fn with_cache(check: impl FnOnce(&std::path::Path, TestRun)) {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), "def test_one(): pass").unwrap();
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        let result = Pytest(ctx).run(&case).unwrap();
        assert_eq!(result.outcome, "pass", "{}", result.output);
        check(ctx.state, result);
    });
}

#[test]
fn startup_probes_are_shared() {
    with_cache(|_, result| {
        assert_eq!(result.rows.iter().filter(|r| r.name == "python:r").count(), 1);
        assert!(!result.rows.iter().any(|r| r.kind == cjin_rows::OUT && r.name.contains("/site-packages/")));
        let (name, hash, probes) = result.group.as_ref().expect("shared startup probes");
        assert!(result.rows.contains(&Row::new(cjin_rows::GROUP, name, hash)));
        assert!(probes.iter().all(|r| r.kind == cjin_rows::STAT));
        assert!(probes.iter().any(|r| r.name == "pytest.py" && r.hash == "-"));
        assert!(!result.rows.iter().any(|r| r.name == "pytest.py"));
    });
}

#[test]
fn environment_bytecode_uses_checked_hashes() {
    with_cache(|state, _| {
        let mut pending = vec![state.join("pycache")];
        let mut count = 0;
        while let Some(dir) = pending.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                } else if path.extension().is_some_and(|ext| ext == "pyc") {
                    assert_eq!(&std::fs::read(&path).unwrap()[4..8], &3_u32.to_le_bytes(), "{path:?}");
                    assert!(!path.to_string_lossy().contains("/sample/"));
                    count += 1;
                }
            }
        }
        assert!(count > 0);
    });
}

#[test]
fn caller_environment_is_a_listing_input() {
    fixture("pytest", &[], |ctx| {
        let mut config = ctx.config.clone();
        config.caller_env.push("CJIN_COLLECTION_GROUP".into());
        let tracer = Fake::new([Traced { code: Some(5), output: "CJIN_COUNT 0\n".into(), ..Default::default() }]);
        let runner = Pytest(Execution { config: &config, tracer: &tracer, ..ctx });
        let listing = runner.list(&config.runners[0], "sample").unwrap();
        assert!(listing.rows.contains(&ctx.evaluator.now(cjin_rows::ENV, "CJIN_COLLECTION_GROUP")));
    });
}

#[test]
fn cached_absolute_import_skips_frame_path_and_name_lookups() {
    fixture("pytest", &["sample/test_a.py", "helper.py"], |ctx| {
        let test = r#"import importlib.util, os, sys
def test_one():
    import helper
    def unexpected(*args):
        raise AssertionError("cached import repeated a lookup")
    saved = sys._getframe, os.path.abspath, importlib.util.resolve_name
    try:
        sys._getframe = os.path.abspath = importlib.util.resolve_name = unexpected
        import helper
    finally:
        sys._getframe, os.path.abspath, importlib.util.resolve_name = saved
"#;
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        std::fs::write(ctx.evaluator.top().join("helper.py"), "").unwrap();
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        let result = Pytest(ctx).run(&case).unwrap();
        assert_eq!(result.outcome, "pass", "{}", result.output);
        assert_eq!(result.imports, [("sample/test_a.py".into(), "helper.py".into())]);
    });
}

#[test]
fn relative_module_filenames_follow_the_working_directory() {
    let files = ["sample/test_a.py", "helper.py", "sample/helper.py"];
    fixture("pytest", &files, |ctx| {
        let test = r#"import os, sys, types
def test_one():
    helper = types.ModuleType('relative_helper')
    helper.__file__ = 'helper.py'
    sys.modules['relative_helper'] = helper
    for directory in ('.', 'sample'):
        os.chdir(directory)
        with open('helper.py') as source:
            source.read()
        import relative_helper
"#;
        for (file, body) in files.iter().zip([test, "first", "second"]) {
            std::fs::write(ctx.evaluator.top().join(file), body).unwrap();
        }
        let result = passing(ctx, ID);
        for file in &files[1..] {
            assert!(result.imports.contains(&(files[0].into(), (*file).into())), "{:?}", result.imports);
        }
    });
}

#[test]
fn listing_registers_only_observed_session_keys_and_keeps_regular_declarations() {
    fixture("pytest", &[], |ctx| {
        let mut config = ctx.config.clone();
        config.caller_env = ["SSH_AUTH_SOCK", "TERM_PROGRAM", "TMPDIR", "FEATURE"].map(String::from).into();
        let listing = Traced {
            code: Some(5),
            output: "CJIN_COUNT 0\nCJIN_ENV [\"SSH_AUTH_SOCK\",\"TMPDIR\",\"HOME\"]\n".into(),
            ..Default::default()
        };
        let tracer = Fake::new([listing]);
        let runner = Pytest(Execution { config: &config, tracer: &tracer, ..ctx });
        let listing = runner.list(&config.runners[0], "sample").unwrap();
        let keys: Vec<_> = listing.rows.iter()
            .filter(|r| matches!(r.kind.as_str(), cjin_rows::session::READ | cjin_rows::ENV))
            .map(|r| (r.kind.as_str(), r.name.as_str())).collect();
        assert_eq!(keys, [(cjin_rows::session::READ, "SSH_AUTH_SOCK"), (cjin_rows::ENV, "FEATURE")]);
        assert_eq!(tracer.calls.lock().unwrap()[0].keep, ["SSH_AUTH_SOCK", "TERM_PROGRAM", "FEATURE"]);
    });
}
