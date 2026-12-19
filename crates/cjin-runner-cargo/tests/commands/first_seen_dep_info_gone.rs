// codechi:test zit
use super::artifacts::{report, run_fixture};
use cjin_rows::{blob_id, Row, WT};
use cjin_runner::{RunError, Runner};
use cjin_store::BuildReads;

#[test]
fn a_program_whose_stored_build_reads_changed_stays_a_refusal() {
    run_fixture(|runner, case, first, _| {
        std::fs::write(first.parent().unwrap().join("main.rs"), "changed").unwrap();
        for gone in [false, true] {
            if gone { std::fs::remove_file(first.join("debug/the-program.d")).unwrap(); }
            let result = runner.run(case);
            assert!(matches!(&result, Err(RunError::Pending { fault: None, message, .. })
                if message.contains("stored build reads changed")), "gone={gone}: {result:?}");
        }
    }, |a, _, store, _, [build, _]| {
        let unit = format!("{}unit:{}", cjin_store::CARGO_EVIDENCE, build.output.lines().last().unwrap());
        store.save_build_reads(&unit, &blob_id(b"built"), &[Row::new(WT, "a/main.rs", blob_id(b"source"))]).unwrap();
        vec![report(&a.join("debug/the-program")); 2]
    });
}

#[test]
fn each_first_seen_program_whose_dep_info_is_gone_is_named_first_first() {
    run_fixture(|runner, case, a, b| {
        for dir in [a, b] { std::fs::remove_file(dir.join("debug/the-program.d")).unwrap(); }
        let result = runner.run(case);
        let Err(RunError::Fatal(message)) = result else { panic!("{result:?}") };
        let first = b.join("debug/the-program");
        let second = a.join("debug/the-program");
        assert!(message.starts_with("4:") && message.split_once(first.to_str().unwrap())
            .is_some_and(|(_, rest)| rest.contains(second.to_str().unwrap())), "{message}");
    }, |a, b, _, _, _| {
        let mut run = report(&a.join("debug/the-program"));
        run.reads.insert(b.join("debug/the-program"));
        vec![run]
    });
}

#[test]
fn a_first_seen_program_whose_dep_info_is_gone_is_a_tool_fault() {
    run_fixture(|runner, case, first, _| {
        std::fs::remove_file(first.join("debug/the-program.d")).unwrap();
        let result = runner.run(case);
        assert!(matches!(&result, Err(RunError::Fatal(m))
            if m.starts_with("4:") && m.contains("the-program") && m.contains("dep-info")), "{result:?}");
    }, |a, _, _, _, _| vec![report(&a.join("debug/the-program"))]);
}
