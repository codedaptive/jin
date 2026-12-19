// codechi:test zit
use super::{artifacts::run_fixture_with_tracer, *};
use cjin_tracer::Traced;

fn dep_info_gone(listing: bool, restored: bool) {
    run_fixture_with_tracer(|runner, case, first, _, tracer| {
        let top = fixture_top();
        let cargo = top.join("cargo");
        let info = first.join("debug/suite-a.d");
        let log = top.parent().unwrap().join("clean-calls");
        let original = fs::read_to_string(&cargo).unwrap();
        let restore = if restored {
            format!("printf '%s\\n' 'suite: check.rs' > '{}'", info.display())
        } else {
            ":".to_owned()
        };
        let arm = format!("case \"$*\" in\nclean\\ *) printf '%s\\n' \"$*\" >> '{}'; {restore}; exit 0 ;;\n", log.display());
        fs::write(&cargo, original.replacen("case \"$*\" in\n", &arm, 1)).unwrap();
        fs::remove_file(info).unwrap();

        if listing {
            let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None };
            let result = runner.list(&config, "a");
            if restored {
                assert!(matches!(&result, Ok(found) if found.tests == ["r:a/test/suite::one"]), "{:?}", result.as_ref().err());
            } else {
                assert!(matches!(&result, Err(cjin_runner::ListingError::Pending { tracer_fault: true, .. })), "{:?}", result.as_ref().err());
            }
        } else {
            let result = runner.run(case);
            if restored {
                assert!(result.is_ok(), "{result:?}");
            } else {
                for result in [result, runner.run(case)] {
                    assert!(result.is_ok(), "{result:?}");
                    let run = result.unwrap();
                    assert_eq!(run.outcome, "pass");
                    for file in ["hidden", "sdk/include/header.h", "sdk/clang.cfg"] {
                        assert!(run.group.as_ref().unwrap().2.iter().any(|row| row.kind == WT && row.name == file), "{run:?}");
                    }
                }
                let notes = runner.notes();
                let harness = first.join("debug/suite-a");
                assert!(notes.iter().any(|line| line.contains("(inputs not known)") && line.contains(harness.to_str().unwrap())
                    && line.contains("r:a/test/suite::one")), "{notes:?}");
            }
        }
        if restored {
            assert!(runner.notes().iter().any(|line| line.contains("built a again")));
        }
        let calls = fs::read_to_string(log).unwrap_or_default();
        assert_eq!(calls.lines().count(), 1, "{calls}");
        let args: Vec<_> = calls.split_whitespace().collect();
        assert_eq!(args, ["clean", "--profile", "test", "--manifest-path", top.join("a/Cargo.toml").to_str().unwrap(), "-p", "a"]);
        let traced = tracer.calls.lock().unwrap();
        assert!(traced.len() >= 3, "expected a traced rebuild: {traced:?}");
        assert!(traced[2].args.iter().any(|arg| arg == "build"), "{traced:?}");
        if !listing && restored {
            assert!(traced.len() >= 4, "expected the test to run after the rebuild: {traced:?}");
        }
    }, |first, _, store, _, [build, _]| {
        use cjin_store::BuildReads;
        let harness = first.join("debug/suite-a");
        script(&harness, r#"case "$*" in
  "--list --format terse") echo 'one: test' ;;
  "--list --ignored --format terse") : ;;
  *) exit 1 ;;
esac"#);
        let hash = cjin_rows::blob_id(&fs::read(harness).unwrap());
        let top = fixture_top();
        for line in build.output.lines() {
            let normalized = line.replace(first.to_str().unwrap(), "$TARGET").replace(top.to_str().unwrap(), "$TOP");
            let key = format!("{}linked-unit:{normalized}", cjin_store::CARGO_EVIDENCE);
            let rows = [cjin_rows::Row::new(WT, "missing", cjin_rows::ABSENT)];
            store.save_build_reads(&key, &hash, &rows).unwrap();
        }
        let run = Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed".into(), ..Default::default() };
        vec![build.clone(), run.clone(), run]
    });
}

#[test]
fn a_missing_listing_harness_is_not_a_tracer_fault() {
    run_fixture_with_tracer(|runner, _, first, _, _| {
        fs::remove_file(first.join("debug/suite-a")).unwrap();
        let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None };
        let result = runner.list(&config, "a");
        assert!(matches!(&result, Err(cjin_runner::ListingError::Pending { tracer_fault: false, .. })), "{:?}", result.as_ref().err());
    }, |first, _, store, _, [build, _]| {
        use cjin_store::BuildReads;
        let harness = first.join("debug/suite-a");
        script(&harness, "exit 0");
        let hash = cjin_rows::blob_id(&fs::read(harness).unwrap());
        let top = fixture_top();
        for line in build.output.lines() {
            let normalized = line.replace(first.to_str().unwrap(), "$TARGET").replace(top.to_str().unwrap(), "$TOP");
            let key = format!("{}linked-unit:{normalized}", cjin_store::CARGO_EVIDENCE);
            store.save_build_reads(&key, &hash, &[cjin_rows::Row::new(WT, "missing", cjin_rows::ABSENT)]).unwrap();
        }
        vec![build.clone()]
    });
}

macro_rules! dep_info_gone_cases {
    ($( $name:ident: ($listing:expr, $restored:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { dep_info_gone($listing, $restored); })+
    };
}

dep_info_gone_cases! {
    dep_info_gone_launch_rebuilt: (false, true),
    dep_info_gone_launch_still_missing: (false, false),
    dep_info_gone_listing_rebuilt: (true, true),
    dep_info_gone_listing_still_missing: (true, false),
}
