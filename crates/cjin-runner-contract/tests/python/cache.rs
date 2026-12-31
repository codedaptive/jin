// codechi:test rit
use super::*;

fn with_cache(check: impl FnOnce(&std::path::Path, TestRun)) {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), "def test_one(): pass").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
        let result = Pytest::new(ctx).run(&case).unwrap();
        assert_eq!(result.outcome, "pass", "{}", result.output);
        check(ctx.state, result);
    });
}

#[test]
fn startup_probes_are_shared() {
    with_cache(|_, result| {
        assert!(!result.rows.iter().any(|r| r.kind == cjin_rows::OUT && r.name.contains("/site-packages/")));
        let (name, hash, probes) = result.group.as_ref().expect("shared startup probes");
        assert_eq!(name, "startup:r");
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
        let runner = Pytest::new(Execution { config: &config, tracer: &tracer, ..ctx });
        let listing = runner.list(&config.runners[0], "sample").unwrap();
        assert!(listing.rows.contains(&ctx.evaluator.now(cjin_rows::ENV, "CJIN_COLLECTION_GROUP")));
    });
}

#[test]
fn listing_registers_only_observed_session_keys_and_keeps_regular_declarations() {
    fixture("pytest", &[], |ctx| {
        let mut config = ctx.config.clone();
        config.caller_env = ["SSH_AUTH_SOCK", "TERM_PROGRAM", "FEATURE"].map(String::from).into();
        let listing = Traced {
            code: Some(5),
            output: "CJIN_COUNT 0\nCJIN_ENV [\"SSH_AUTH_SOCK\",\"TMPDIR\",\"HOME\"]\n".into(),
            ..Default::default()
        };
        let tracer = Fake::new([listing]);
        let runner = Pytest::new(Execution { config: &config, tracer: &tracer, ..ctx });
        let listing = runner.list(&config.runners[0], "sample").unwrap();
        let keys: Vec<_> = listing.rows.iter()
            .filter(|r| matches!(r.kind.as_str(), cjin_rows::session::READ | cjin_rows::ENV))
            .map(|r| (r.kind.as_str(), r.name.as_str())).collect();
        assert_eq!(keys, [
            (cjin_rows::session::READ, "SSH_AUTH_SOCK"), (cjin_rows::ENV, "SSH_AUTH_SOCK"),
            (cjin_rows::ENV, "TERM_PROGRAM"), (cjin_rows::ENV, "FEATURE"),
        ]);
        assert_eq!(tracer.calls.lock().unwrap()[0].keep, ["SSH_AUTH_SOCK", "TERM_PROGRAM", "FEATURE"]);
    });
}
