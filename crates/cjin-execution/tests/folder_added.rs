// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{RowSource, LIST};
use cjin_runner::RunError;
use cjin_tracer::Traced;
use std::collections::BTreeSet;
use tracer_fake::Fake;

#[test]
fn a_file_added_to_a_read_folder_during_the_run_leaves_the_result_not_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("dir")).unwrap();
    std::fs::write(top.join("dir/a.py"), "a").unwrap();
    let evaluator = Evaluator::new(&top);
    let tracer = Fake::new([Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }]);
    let tracked = BTreeSet::new();
    let ctx = Execution {
        config: &Default::default(),
        tracer: &tracer,
        evaluator: &evaluator,
        state: &top,
        tools: None,
        events: Some(&|_| (BTreeSet::new(), false)),
        tracked: &tracked,
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let started = begin(&ctx);
    let listed = evaluator.now(LIST, "dir");
    assert_eq!(evaluator.current(&listed), listed.hash);
    let command = Command {
        program: "python".into(), tests: vec!["p:test".into()], cases: 1, args: vec![], cwd: top.clone(), env: vec![], rows: vec![listed],
        graph: None, quiet: None, grace: std::time::Duration::ZERO, untracked: Vec::new(),
    };
    std::fs::write(top.join("dir/b.py"), "b").unwrap();
    let result = execute(&ctx, &case, started, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {});
    let Err(refused) = result else { panic!("the result was kept") };
    let RunError::Pending { message, .. } = refused.error else { panic!("refused, but not as changed while running") };
    assert!(message.contains("dir changed while"), "{message}");
}
