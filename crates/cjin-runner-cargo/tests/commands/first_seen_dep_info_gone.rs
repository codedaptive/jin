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
        assert_eq!(notes.iter().filter(|n| n.contains("(inputs not known)")).count(), 2, "{notes:?}");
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
fn first_seen_missing_dep_info_keeps_a_pass() { single(0, "test one ... ok\ntest result: ok. 1 passed; 0 failed", "pass"); }
#[test]
fn first_seen_missing_dep_info_keeps_a_failure() { single(101, "test one ... FAILED\ntest result: FAILED. 0 passed; 1 failed", "fail"); }
fn single(code: i32, output: &str, expected: &str) {
    run_fixture(|runner, case, first, _| {
        std::fs::write(super::fixture_top().join("hidden"), "unread").unwrap();
        std::fs::remove_file(first.join("debug/the-program.d")).unwrap();
        for attempt in 1..=2 {
            let run = runner.run(case).unwrap();
            assert_eq!(run.outcome, expected, "attempt {attempt}");
            covers_hidden(&run);
            let notes = runner.notes();
            assert!(notes.iter().any(|m| m.starts_with("could not prepare a/bin/the-program:") && m.contains("dep-info")), "{notes:?}");
            assert!(notes.iter().any(|m| m.contains("the-program (inputs not known)") && m.contains("r:a/test/suite::one")), "{notes:?}");
        }
    }, |a, _, _, _, [build, _]| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(code);
        run.output = output.into();
        vec![run.clone(), build.clone(), run]
    });
}
#[test]
fn a_new_file_invalidates_wide_cover_and_a_rebuild_restores_precise_inputs() {
    use cjin_rows::{RowSource, LIST};
    run_fixture(|runner, case, first, _| {
        let top = super::fixture_top();
        let info = first.join("debug/the-program.d");
        std::fs::remove_file(&info).unwrap();
        let clean = format!("if [[ $1 == clean ]]; then echo 'the-program: main.rs data' > '{}'; exit 0; fi", info.display());
        let script = std::fs::read_to_string(top.join("cargo")).unwrap();
        super::script(&top.join("cargo"), &format!("{clean}\n{script}"));
        std::fs::create_dir_all(top.join("sdk/include")).unwrap();
        let wide = runner.run(case).unwrap();
        assert_eq!(wide.outcome, "pass");
        covers_hidden(&wide);
        let notes = runner.notes();
        assert_eq!(notes.iter().filter(|n| n.contains("(inputs not known)")).count(), 1);
        let evaluator = super::Evaluator::new(&top);
        for dir in ["", "sdk/include"] {
            let listing = wide.group.as_ref().unwrap().2.iter().find(|r| r.kind == LIST && r.name == dir).unwrap();
            assert_eq!(evaluator.current(listing), listing.hash);
            std::fs::write(top.join(dir).join("new.h"), "added").unwrap();
            evaluator.forget();
            assert_ne!(evaluator.current(listing), listing.hash);
        }
        let precise = runner.run(case).unwrap();
        assert_eq!(precise.outcome, "pass");
        assert!(info.is_file());
        assert!(!precise.group.unwrap().2.iter().any(|r| r.kind == WT && r.name == "hidden"));
        assert_eq!(runner.notes(), notes);
    }, |a, _, _, _, [build, _]| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(0);
        run.output = "test one ... ok\ntest result: ok. 1 passed; 0 failed".into();
        vec![run.clone(), build.clone(), run]
    });
}
#[test]
fn first_seen_missing_dep_info_keeps_both_file_results() { mixed(false); }
#[test]
fn bounded_preparation_keeps_both_file_results() { mixed(true); }
fn mixed(bounded: bool) {
    run_fixture(|runner, case, first, _| {
        if bounded { cjin_runner::bound_invocation(std::time::Instant::now() + std::time::Duration::from_secs(120)); }
        std::fs::write(super::fixture_top().join("hidden"), "unread").unwrap();
        std::fs::remove_file(first.join("debug/the-program.d")).unwrap();
        let mut two = case.clone();
        two.id = "r:a/test/suite::two".into();
        let cjin_cases::TestKind::Cargo { name, .. } = &mut two.kind else { panic!() };
        *name = "two".into();
        let runs = match (bounded, runner.run_file(&[case, &two])) {
            (true, Err(RunError::Bounded { kept, .. })) => kept.into_iter().map(Option::unwrap).collect(),
            (false, Ok(runs)) => runs,
            other => panic!("{other:?}"),
        };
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
        vec![run, cjin_tracer::Traced { over_limit: bounded, ..build.clone() }]
    });
}
#[test]
fn known_program_losing_dep_info_after_prepare_is_refused() {
    run_fixture(|runner, case, first, outside| {
        let original = std::fs::read_to_string(super::fixture_top().join("cargo")).unwrap();
        let harness = first.join("debug/suite-a.d");
        let arm = format!("case \"$*\" in\nclean\\ *) printf '%s\\n' 'suite: check.rs' > '{}'; /bin/rm '{}'; exit 0 ;;\n",
            harness.display(), outside.join("debug/the-program.d").display());
        std::fs::write(super::fixture_top().join("cargo"), original.replacen("case \"$*\" in\n", &arm, 1)).unwrap();
        std::fs::remove_file(harness).unwrap();
        let result = runner.run(case);
        assert!(matches!(&result, Err(RunError::Pending { message, fault: None, .. })
            if message.contains("cannot register") && message.contains("the-program") && message.contains("dep-info")), "{result:?}");
    }, |_, outside, store, _, [build, _]| {
        store.learn_program("r:a/test/suite::one", "b/bin/the-program").unwrap();
        vec![build.clone(), report(&outside.join("debug/the-program"))]
    });
}
