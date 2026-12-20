// codechi:test rit
use super::*;
use cjin_runner::RunError;
use cjin_tracer::Traced;
pub(super) use super::command_fixture::{report, run_fixture, run_fixture_with_tracer, workspace};

pub(super) fn local(result: Result<cjin_runner::TestRun, RunError>, reason: &str) {
    assert!(matches!(&result, Err(RunError::Pending { tree_changed: false, fault: None, message, .. })
        if message.contains(reason)), "{result:?}");
}

#[test]
fn unreported_examples_and_matching_out_copies_are_refused() {
    run_fixture(|runner, case, _, _| {
        for _ in 0..2 {
            local(runner.run(case), "did not attribute");
        }
    }, |_, dir, _, _, _| ["debug/examples/demo", "debug/build/b/abc/out/the-program"].map(|p| report(&dir.join(p))).into());
}

#[test]
fn stale_release_from_another_build_is_refused() {
    run_fixture(|runner, case, _, _| local(runner.run(case), "did not attribute"),
        |_, dir, _, _, _| vec![report(&dir.join("release/the-program"))]);
}

#[test]
fn each_workspace_program_is_learned_even_when_its_bytes_are_identical() {
    run_fixture(|runner, case, _, _| {
        for owner in ["a", "b"] {
            let expected = format!("{owner}/bin/the-program");
            assert!(matches!(runner.run(case), Err(RunError::Learned(names)) if names == [expected.clone()]));
        }
    }, |a, b, _, _, _| [a, b].map(|d| report(&d.join("debug/the-program"))).into());
}

#[test]
fn a_write_and_an_external_replacement_refuse_only_the_reader() {
    run_fixture(|runner, case, _, dir| {
        let bin = dir.join("debug/the-program");
        let replacement = dir.join("replacement");
        fs::write(&replacement, "built").unwrap();
        fs::rename(replacement, bin).unwrap();
        local(runner.run(case), "for writing");
        assert!(matches!(runner.run(case), Err(RunError::Pending { tree_changed: true, retry_on_change: None, .. })));
    }, |_, dir, _, _, _| {
        let path = dir.join("debug/the-program");
        vec![Traced { writes: [path.clone()].into(), ..report(&path) }, report(&path)]
    });
}

#[test]
fn a_failure_reported_by_a_run_that_saw_an_edit_is_kept() {
    run_fixture(|runner, case, _, dir| {
        let bin = dir.join("debug/the-program");
        let replacement = dir.join("replacement");
        fs::write(&replacement, "built").unwrap();
        fs::rename(replacement, bin).unwrap();
        local(runner.run(case), "for writing");
        let result = runner.run(case);
        let Err(RunError::Partial(kept)) = result else { panic!("expected kept failure: {result:?}") };
        let [Some(run)] = kept.as_slice() else { panic!("expected one kept failure: {kept:?}") };
        assert_eq!(run.outcome, "fail");
        assert_eq!(run.reason, Some(cjin_runner::Reason::Reported));
        assert_eq!(run.output, "assertion failed\n");
        assert!(!run.rows.is_empty());
        assert!(run.rows.iter().all(|row| row.hash == cjin_rows::UNCHECKED));
    }, |_, dir, _, _, _| {
        let path = dir.join("debug/the-program");
        vec![
            Traced { writes: [path.clone()].into(), ..report(&path) },
            Traced {
                code: Some(1),
                output: "running 1 test\ntest one ... FAILED\n\n---- one stdout ----\nassertion failed\nfailures:\n    one\ntest result: FAILED. 0 passed; 1 failed\n".into(),
                ..report(&path)
            },
        ]
    });
}

#[test]
fn target_tmp_scratch_and_the_launched_copy_are_not_product_reads() {
    run_fixture(|runner, case, _, _| {
        let run = runner.run(case).unwrap();
        assert!(!run.rows.iter().any(|row| row.name.contains("scratch") || row.name.contains("suite-a")));
        local(runner.run(case), "did not attribute");
    }, |first, outside, _, _, _| {
        let copy = outside.parent().unwrap().join(format!("bin/suite-a-{}", &cjin_rows::blob_id(b"built")[..16]));
        script(&first.join("tmp/program"), "exit 0");
        let paths = [first.join("tmp/scratch"), outside.join("tmp/scratch"), copy];
        let created = paths[..2].iter().cloned().collect();
        vec![Traced { reads: paths.into(), created, ..Default::default() }, report(&first.join("tmp/program"))]
    });
}

#[test]
fn prior_scratch_and_nonexclusive_writes_are_refused() {
    run_fixture(|runner, case, _, _| {
        for _ in 0..2 { local(runner.run(case), "did not attribute"); }
    }, |first, outside, _, _, _| {
        let path = first.join("tmp/scratch");
        vec![report(&outside.join("tmp/scratch")), Traced { writes: [path.clone()].into(), ..report(&path) }]
    });
}
