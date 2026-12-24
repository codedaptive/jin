// codechi:test zit
use super::{artifacts::run_fixture_with_tracer, *};
use cjin_store::BuildReads;

fn program_dep_info_gone(restored: bool) {
    run_fixture_with_tracer(|runner, case, _, outside, tracer| {
        let top = fixture_top();
        let cargo = top.join("cargo");
        let info = outside.join("debug/the-program.d");
        let log = top.parent().unwrap().join("clean-calls");
        let original = fs::read_to_string(&cargo).unwrap();
        let restore = if restored {
            format!("printf '%s\\n' 'the-program: main.rs data' > '{}'", info.display())
        } else {
            ":".to_owned()
        };
        let arm = format!("case \"$*\" in\nclean\\ *) printf '%s\\n' \"$*\" >> '{}'; {restore}; exit 0 ;;\n", log.display());
        fs::write(&cargo, original.replacen("case \"$*\" in\n", &arm, 1)).unwrap();
        fs::remove_file(info).unwrap();
        command_fixture::settled();

        let result = runner.run(case);
        let calls = fs::read_to_string(&log).unwrap_or_default();
        assert_eq!(calls.lines().count(), 1, "expected a clean before the run: {result:?}");
        let args: Vec<_> = calls.split_whitespace().collect();
        assert_eq!(args, ["clean", "--profile", "test", "--manifest-path", top.join("b/Cargo.toml").to_str().unwrap(), "-p", "b"]);
        if restored {
            assert!(result.is_ok(), "{result:?}");
            assert!(runner.notes().iter().any(|line| line.contains("built b again")));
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
            let program = outside.join("debug/the-program");
            assert!(notes.iter().any(|line| line.contains("(inputs not known)") && line.contains(program.to_str().unwrap())
                && line.contains("r:a/test/suite::one")), "{notes:?}");
        }
        let calls = fs::read_to_string(log).unwrap_or_default();
        assert_eq!(calls.lines().count(), 1, "{calls}");
        let traced = tracer.calls.lock().unwrap();
        assert_eq!(traced.len(), if restored { 5 } else { 6 }, "{traced:?}");
        assert!(traced[2].args.iter().any(|arg| arg == "build"), "{traced:?}");
        assert!(traced[3].args.iter().any(|arg| arg == "build"), "{traced:?}");
    }, |_, outside, store, _, [a, b]| {
        store.learn_program("r:a/test/suite::one", "b/bin/the-program").unwrap();
        let mut replies = vec![a.clone(), b.clone()];
        if restored {
            replies.push(artifacts::report(&outside.join("debug/the-program")));
        } else {
            let mut run = artifacts::report(&outside.join("debug/the-program"));
            run.code = Some(0);
            run.output = "test one ... ok\ntest result: ok. 1 passed; 0 failed".into();
            replies.extend([run.clone(), run]);
        }
        replies
    });
}

macro_rules! program_dep_info_gone_cases {
    ($( $name:ident: $restored:expr ),+ $(,)?) => {
        $(#[test] fn $name() { program_dep_info_gone($restored); })+
    };
}

program_dep_info_gone_cases! {
    program_dep_info_gone_rebuilt: true,
    program_dep_info_gone_still_missing: false,
}
