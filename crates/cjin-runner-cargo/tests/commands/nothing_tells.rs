// codechi:test zit
use super::command_fixture::{fixture_top, report, run_fixture, settled};
use cjin_rows::WT;
use cjin_runner::Runner;
use std::path::Path;

#[test]
fn a_started_system_tool_is_not_treated_as_an_untold_built_program() {
    run_fixture(|runner, case, _, _| {
        std::fs::write(fixture_top().join("hidden"), "unread").unwrap();
        settled();
        let result = runner.run(case);
        let run = result.unwrap();
        assert_eq!(run.outcome, "pass");
        assert!(run.rows.iter().any(|row| row.kind == cjin_rows::PROGRAM && row.name == "/usr/bin/true"), "{run:?}");
        assert!(!run.rows.iter().any(|row| row.kind == WT && row.name == "hidden"), "{run:?}");
        assert!(!run.group.iter().any(|(_, _, rows)| rows.iter().any(|row| row.kind == WT && row.name == "hidden")), "{run:?}");
        let notes = runner.notes();
        assert!(!notes.iter().any(|note| note.contains("/usr/bin/true") && note.contains("(inputs not known)")), "{notes:?}");
    }, |_, _, _, _, _| {
        let program = Path::new("/usr/bin/true");
        let mut run = report(program);
        run.programs.insert(program.into(), cjin_rows::blob_id(&std::fs::read(program).unwrap()));
        run.code = Some(0);
        run.output = "test one ... ok\ntest result: ok. 1 passed; 0 failed".into();
        vec![run]
    });
}
