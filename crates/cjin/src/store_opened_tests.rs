// codechi:test zit
use super::{open_store, store_opened, OpenMode, StoreCall};
use crate::context::unresolved_tests::unresolved;
use cjin_cases::RunnerConfig;
use cjin_store::{Observations, Recorded, SavedRun};

#[test]
fn saves_swift_skip_output_by_configured_runner_kind() {
    let mut failed = Vec::new();
    for (runner, expected) in [("sw", "skipped"), ("py", "error")] {
        let row = std::panic::catch_unwind(|| {
            let state = tempfile::tempdir().unwrap();
            let mut ctx = unresolved(state.path());
            ctx.config.runners = vec![
                RunnerConfig { name: "sw".into(), kind: "swift".into(), roots: vec![], program: None },
                RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec![], program: None },
            ];
            let db = store_opened(&ctx, OpenMode::Write, &StoreCall::new()).unwrap();
            let test = format!("{runner}:t");
            db.save_runs_made_with(
                &[SavedRun {
                    test: &test, key: "k", rows: &[cjin_rows::Row::new("wt", "t.rs", "hash")],
                    duration_ms: Some(1), platform: "p", outcome: "error", reason: None,
                    output: "the test was skipped when run, so it proves nothing", caller: "test", group: None,
                }],
                runner, "root", &[("tool".into(), "1".into())], &[],
            ).unwrap();
            drop(db);
            let plain = open_store(
                &ctx.state_folder, ctx.name.as_deref().expect("fixture repository has a commit"),
                ctx.repo.id.as_deref().expect("fixture repository has a commit"), OpenMode::Write,
            ).unwrap();
            let seen = plain.observations_of(std::slice::from_ref(&test)).unwrap();
            let records = &seen[&(test, "k".into())];
            assert!(matches!(records.as_slice(), [Recorded::Read(record)] if record.outcome == expected), "{runner}: {records:?}");
        });
        if row.is_err() {
            failed.push(runner);
        }
    }
    assert!(failed.is_empty(), "failed runners: {failed:?}");
}
