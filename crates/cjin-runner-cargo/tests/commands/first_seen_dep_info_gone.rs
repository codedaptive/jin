// codechi:test zit
use super::artifacts::{report, run_fixture};
use cjin_rows::{blob_id, Row, WT};
use cjin_runner::{Ending, RunError, Runner};
use super::mixed::{covers_hidden, mixed};
use cjin_store::BuildReads;
#[test]
fn a_program_whose_stored_build_reads_changed_stays_a_refusal() {
    run_fixture(|runner, case, _, outside| {
        std::fs::write(super::fixture_top().join("b/main.rs"), "changed").unwrap();
        for gone in [false, true] {
            if gone { std::fs::remove_file(outside.join("debug/the-program.d")).unwrap(); }
            super::command_fixture::settled();
            let result = runner.run(case);
            assert!(matches!(&result, Err(RunError { ending: Ending::Pending { fault: None, message, .. }, .. })
                if message.contains("stored build reads changed")), "gone={gone}: {result:?}");
        }
    }, |_, outside, store, unit, _| {
        store.save_build_reads(unit, &blob_id(b"built"), &[Row::new(WT, "b/main.rs", blob_id(b"source"))]).unwrap();
        vec![report(&outside.join("debug/the-program")); 2]
    });
}
#[test]
fn a_tracer_fault_still_learns_a_new_program_with_dep_info() {
    run_fixture(|runner, case, _, _| {
        let result = runner.run(case);
        assert!(matches!(&result, Err(RunError { ending: Ending::Learned(keys), .. }) if keys == &["a/bin/the-program"]), "{result:?}");
        assert!(runner.notes().iter().any(|note| note.contains("child (ReadLost)")));
    }, |a, _, _, _, _| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(0);
        run.output = "test one ... ok\ntest result: ok. 1 passed; 0 failed".into();
        run.unseen.push("child (ReadLost)".into());
        vec![run]
    });
}

#[test]
fn each_first_seen_program_whose_dep_info_is_gone_is_named() {
    run_fixture(|runner, case, a, b| {
        for dir in [a, b] { std::fs::remove_file(dir.join("debug/the-program.d")).unwrap(); }
        super::command_fixture::settled();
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

#[test]
fn unreadable_program_dep_info_is_unknown_not_cargo_graph() {
    run_fixture(|runner, case, a, _| {
        let program = a.join("debug/the-program");
        let info = program.with_extension("d");
        std::fs::remove_file(&info).unwrap();
        std::fs::create_dir(&info).unwrap();
        std::fs::write(super::fixture_top().join("hidden"), "unread").unwrap();
        super::command_fixture::settled();
        let result = runner.run(case);
        assert!(result.is_ok(), "{result:?}");
        let run = result.unwrap();
        assert_eq!(run.outcome, "pass");
        covers_hidden(&run);
        let notes = runner.notes();
        assert!(notes.iter().any(|note| note.contains("(inputs not known)")
            && note.contains(&program.display().to_string())), "{notes:?}");
    }, |a, _, _, _, _| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(0);
        run.output = "test one ... ok\ntest result: ok. 1 passed; 0 failed".into();
        vec![run]
    });
}

#[test]
fn unreadable_dep_info_stages_unknown_inputs() {
    run_fixture(|runner, case, a, _| {
        let harness = a.join("debug/suite-a");
        let info = harness.with_extension("d");
        std::fs::remove_file(&info).unwrap();
        std::fs::create_dir(&info).unwrap();
        std::fs::write(super::fixture_top().join("hidden"), "unread").unwrap();
        super::command_fixture::settled();
        let result = runner.run(case);
        assert!(result.is_ok(), "{result:?}");
        let run = result.unwrap();
        assert_eq!(run.outcome, "pass");
        covers_hidden(&run);
        let notes = runner.notes();
        let unknown: Vec<_> = notes.iter().filter(|note| note.contains("(inputs not known)")).collect();
        assert_eq!(unknown.len(), 1, "{notes:?}");
        assert!(unknown[0].contains(&harness.display().to_string()), "{notes:?}");
    }, |a, _, _, _, [build, _]| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(0);
        run.output = "test one ... ok\ntest result: ok. 1 passed; 0 failed".into();
        vec![build.clone(), run]
    });
}

#[test]
fn told_and_untold_keeps_cover_once() {
    run_fixture(|runner, case, a, b| {
        std::fs::write(super::fixture_top().join("hidden"), "unread").unwrap();
        std::fs::remove_file(b.join("debug/the-program.d")).unwrap();
        super::command_fixture::settled();
        let result = runner.run(case).unwrap();
        assert_eq!(result.outcome, "pass");
        covers_hidden(&result);
        let notes = runner.notes();
        let unknown: Vec<_> = notes.iter().filter(|n| n.contains("(inputs not known)")).collect();
        assert_eq!(unknown.len(), 1, "{notes:?}");
        assert!(unknown[0].contains(&b.join("debug/the-program").display().to_string()), "{notes:?}");
        assert!(!unknown[0].contains(&a.join("debug/the-program").display().to_string()), "{notes:?}");
    }, |a, b, _, _, _| {
        let mut run = report(&a.join("debug/the-program"));
        run.reads.insert(b.join("debug/the-program"));
        run.code = Some(0);
        run.output = "test one ... ok\ntest result: ok. 1 passed; 0 failed".into();
        vec![run]
    });
}

#[test]
fn first_seen_missing_dep_info_keeps_a_pass() { single(0, "test one ... ok\ntest result: ok. 1 passed; 0 failed", "pass"); }
#[test]
fn first_seen_missing_dep_info_keeps_a_failure() { single(101, "test one ... FAILED\ntest result: FAILED. 0 passed; 1 failed", "fail"); }
fn single(code: i32, output: &str, expected: &str) {
    run_fixture(|runner, case, first, _| {
        std::fs::write(super::fixture_top().join("hidden"), "unread").unwrap();
        std::fs::remove_file(first.join("debug/the-program.d")).unwrap();
        super::command_fixture::settled();
        let initial = runner.run(case).unwrap();
        assert_eq!(initial.outcome, expected);
        covers_hidden(&initial);
        let notes = runner.notes();
        assert!(!notes.iter().any(|m| m.starts_with("could not prepare a/bin/the-program:")), "{notes:?}");
        assert!(notes.iter().any(|m| m.contains("the-program (inputs not known)") && m.contains("r:a/test/suite::one")), "{notes:?}");
    }, |a, _, _, _, _| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(code);
        run.output = output.into();
        vec![run]
    });
}
#[test]
fn a_new_file_invalidates_wide_cover_for_untold_program() {
    use cjin_rows::{RowSource, LIST};
    run_fixture(|runner, case, first, _| {
        let top = super::fixture_top();
        let info = first.join("debug/the-program.d");
        std::fs::remove_file(&info).unwrap();
        std::fs::create_dir_all(top.join("sdk/include")).unwrap();
        super::command_fixture::settled();
        let wide = runner.run(case).unwrap();
        assert_eq!(wide.outcome, "pass");
        covers_hidden(&wide);
        let notes = runner.notes();
        assert_eq!(notes.iter().filter(|n| n.contains("(inputs not known)")).count(), 1);
        let evaluator = super::Evaluator::new(&top).set_up().unwrap();
        for dir in [".", "sdk/include"] {
            let listing = wide.group.as_ref().unwrap().2.iter().find(|r| r.kind == LIST && r.name == dir).unwrap();
            assert_eq!(evaluator.current(listing), listing.hash);
            std::fs::write(top.join(dir).join("new.h"), "added").unwrap();
            evaluator.forget();
            assert_ne!(evaluator.current(listing), listing.hash);
        }
    }, |a, _, _, _, _| {
        let mut run = report(&a.join("debug/the-program"));
        run.code = Some(0);
        run.output = "test one ... ok\ntest result: ok. 1 passed; 0 failed".into();
        vec![run]
    });
}
#[test]
fn first_seen_missing_dep_info_keeps_both_file_results() { mixed(); }
#[test]
fn known_program_losing_dep_info_keeps_its_result() {
    run_fixture(|runner, case, first, outside| {
        let original = std::fs::read_to_string(super::fixture_top().join("cargo")).unwrap();
        let harness = first.join("debug/suite-a.d");
        let arm = format!("case \"$*\" in\nclean\\ *) printf '%s\\n' 'suite: check.rs' > '{}'; /bin/rm '{}'; exit 0 ;;\n",
            harness.display(), outside.join("debug/the-program.d").display());
        std::fs::write(super::fixture_top().join("cargo"), original.replacen("case \"$*\" in\n", &arm, 1)).unwrap();
        std::fs::remove_file(harness).unwrap();
        super::command_fixture::settled();
        let result = runner.run(case);
        assert!(result.is_ok(), "{result:?}");
        let run = result.unwrap();
        assert_eq!(run.outcome, "pass");
        for file in ["hidden", "sdk/include/header.h", "sdk/clang.cfg"] {
            assert!(run.group.as_ref().unwrap().2.iter().any(|row| row.kind == WT && row.name == file), "{run:?}");
        }
        let notes = runner.notes();
        let program = outside.join("debug/the-program");
        assert!(notes.iter().any(|line| line.contains(program.to_str().unwrap()) && line.contains("(inputs not known)")
            && line.contains("r:a/test/suite::one")), "{notes:?}");
    }, |_, outside, store, _, [build, _]| {
        store.learn_program("r:a/test/suite::one", "b/bin/the-program").unwrap();
        let mut run = report(&outside.join("debug/the-program"));
        run.code = Some(0);
        run.output = "test one ... ok\ntest result: ok. 1 passed; 0 failed".into();
        vec![build.clone(), run]
    });
}
