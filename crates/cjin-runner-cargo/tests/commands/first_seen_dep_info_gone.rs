// codechi:test zit
use super::artifacts::{report, run_fixture};
use cjin_rows::{blob_id, Row, WT};
use cjin_runner::{RunError, Runner, TestRun};
use cjin_store::BuildReads;

#[test]
fn a_program_whose_stored_build_reads_changed_stays_a_refusal() {
    run_fixture(|runner, case, _, outside| {
        std::fs::write(super::fixture_top().join("b/main.rs"), "changed").unwrap();
        for gone in [false, true] {
            if gone { std::fs::remove_file(outside.join("debug/the-program.d")).unwrap(); }
            let result = runner.run(case);
            assert!(matches!(&result, Err(RunError::Pending { fault: None, message, .. })
                if message.contains("stored build reads changed")), "gone={gone}: {result:?}");
        }
    }, |_, outside, store, unit, _| {
        store.save_build_reads(unit, &blob_id(b"built"), &[Row::new(WT, "b/main.rs", blob_id(b"source"))]).unwrap();
        vec![report(&outside.join("debug/the-program")); 2]
    });
}

#[test]
fn each_first_seen_program_whose_dep_info_is_gone_is_named() {
    run_fixture(|runner, case, a, b| {
        for dir in [a, b] { std::fs::remove_file(dir.join("debug/the-program.d")).unwrap(); }
        assert_eq!(runner.run(case).unwrap().outcome, "error");
        let notes = runner.notes();
        for program in [a.join("debug/the-program"), b.join("debug/the-program")] {
            let named = format!("{} (inputs not known)", program.display());
            assert!(notes.iter().any(|message| message.contains(&named)), "{named}: {notes:?}");
        }
    }, |a, b, _, _, [first, second]| {
        let mut run = report(&a.join("debug/the-program"));
        run.reads.insert(b.join("debug/the-program"));
        vec![run, first.clone(), second.clone()]
    });
}

fn covers_hidden(run: &TestRun) {
    assert!(run.group.iter().any(|(_, _, members)| members.iter().any(|r| r.kind == WT && r.name == "hidden")), "{run:?}");
}

#[test]
fn first_seen_missing_dep_info_keeps_a_pass() {
    single(0, "test one ... ok\ntest result: ok. 1 passed; 0 failed", "pass");
}

#[test]
fn first_seen_missing_dep_info_keeps_a_failure() {
    single(101, "test one ... FAILED\ntest result: FAILED. 0 passed; 1 failed", "fail");
}

fn single(code: i32, output: &str, expected: &str) {
    run_fixture(|runner, case, first, _| {
        std::fs::write(super::fixture_top().join("hidden"), "unread").unwrap();
        std::fs::remove_file(first.join("debug/the-program.d")).unwrap();
        let run = runner.run(case).unwrap();
        assert_eq!(run.outcome, expected);
        covers_hidden(&run);
        let notes = runner.notes();
        assert!(notes.iter().any(|m| m.contains("the-program") && m.contains("inputs not known")
            && m.contains("r:a/test/suite::one")), "{notes:?}");
    }, |a, _, _, _, [build, _]| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(code);
        run.output = output.into();
        vec![run, build.clone()]
    });
}

#[test]
fn first_seen_missing_dep_info_keeps_both_file_results() {
    run_fixture(|runner, case, first, _| {
        std::fs::write(super::fixture_top().join("hidden"), "unread").unwrap();
        std::fs::remove_file(first.join("debug/the-program.d")).unwrap();
        let mut two = case.clone();
        two.id = "r:a/test/suite::two".into();
        let cjin_cases::TestKind::Cargo { name, .. } = &mut two.kind else { panic!() };
        *name = "two".into();
        let runs = runner.run_file(&[case, &two]).unwrap();
        assert_eq!(runs.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), ["fail", "pass"]);
        for run in &runs {
            assert_eq!(run.reason, Some(cjin_runner::Reason::Reported));
            covers_hidden(run);
        }
        let notes = runner.notes();
        assert!(notes.iter().any(|m| m.contains("the-program") && m.contains("inputs not known")
            && m.contains("r:a/test/suite::one") && m.contains("r:a/test/suite::two")), "{notes:?}");
    }, |a, _, _, _, [build, _]| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(101);
        run.output = "test one ... FAILED\ntest two ... ok\ntest result: FAILED. 1 passed; 1 failed".into();
        vec![run, build.clone()]
    });
}

#[test]
fn known_program_losing_dep_info_after_prepare_is_refused() {
    run_fixture(|runner, case, first, outside| {
        let cargo = super::fixture_top().join("cargo");
        let original = std::fs::read_to_string(&cargo).unwrap();
        let harness = first.join("debug/suite-a.d");
        let program = outside.join("debug/the-program.d");
        let arm = format!("case \"$*\" in\nclean\\ *) printf '%s\\n' 'suite: check.rs' > '{}'; /bin/rm '{}'; exit 0 ;;\n",
            harness.display(), program.display());
        std::fs::write(cargo, original.replacen("case \"$*\" in\n", &arm, 1)).unwrap();
        std::fs::remove_file(harness).unwrap();
        let result = runner.run(case);
        assert!(matches!(&result, Err(RunError::Pending { message, fault: None, .. })
            if message.contains("cannot register") && message.contains("the-program") && message.contains("dep-info")), "{result:?}");
    }, |_, outside, store, _, [build, _]| {
        store.learn_program("r:a/test/suite::one", "b/bin/the-program").unwrap();
        vec![build.clone(), report(&outside.join("debug/the-program"))]
    });
}
