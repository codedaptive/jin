use cjin_cases::{TestCase, TestKind};
use cjin_execution::{begin, changed_since, execute, Command, Context, Evaluator};
use cjin_repo::Repo;
use cjin_rows::{Row, WT};
use cjin_tracer::Traced;
use std::time::SystemTime;

fn context(dir: &std::path::Path) -> Context {
    let report = Traced { unseen: vec!["reader".into()], ..Default::default() };
    Context {
        repo: Repo { top: dir.into(), id: "r".into() },
        config: Default::default(),
        tracked: Default::default(),
        visible: Default::default(),
        evaluator: Evaluator::new(dir),
        state: dir.join("state"),
        tools: None,
        watch: None,
        tracer: Box::new(tracer_fake::Fake(std::sync::Mutex::new([report].into()))),
    }
}
#[test]
fn session_paths_and_edit_detection() {
    let tmp = tempfile::tempdir().unwrap();
    let ctx = context(tmp.path());
    assert!(ctx.runner("missing").is_none());
    assert_eq!(ctx.pycache(), tmp.path().join("state/pycache"));
    assert_eq!(ctx.bin_dir(), tmp.path().join("state/bin"));
    ctx.evaluator.now(WT, "x");
    std::fs::write(tmp.path().join("x"), "data").unwrap();
    begin(&ctx);
    let row = ctx.evaluator.now(WT, "x");
    assert_ne!(row.hash, "-");
    assert_eq!(changed_since(&ctx, &[], &[row], SystemTime::UNIX_EPOCH), Some("x".into()));
    assert_eq!(changed_since(&ctx, &[Row::new(WT, "missing", "-")], &[], SystemTime::UNIX_EPOCH), None);
}
#[test]
fn unseen_reader_refuses_recording() {
    let tmp = tempfile::tempdir().unwrap();
    let ctx = context(tmp.path());
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let command = Command {
        program: "python".into(),
        args: vec![],
        cwd: tmp.path().into(),
        env: vec![],
        skip: vec![],
        rows: vec![],
        graph: None,
    };
    let run = execute(&ctx, &case, SystemTime::now(), command).unwrap();
    assert!(run.refused.unwrap().contains("could not see reader"));
}
