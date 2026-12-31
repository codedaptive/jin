// codechi:test rit
use super::build_folders::git;
use super::fake::{config as fake_config, driver, tree, Answer};
use super::*;
#[test]
fn a_failed_rebuild_cancels_the_pending_cache_of_the_build_before_it() {
    for (rebuild_fails, placed) in [(false, true), (true, false)] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        let source = "app/Tests/ATests/A.swift";
        let tracked = tree(&top, &[("app/Package.swift", "package\n"), (source, "test A\n")]);
        git(&top, &["init", "-q"]);
        git(&top, &["add", "app"]);
        git(&top, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "sample"]);
        let commit = git(&top, &["rev-parse", "HEAD"]);
        let described = r#"{"dependencies": [], "products": [], "targets": [
            {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["A.swift"], "type": "test"}]}"#;
        let dumped = r#"{"dependencies": [], "products": [], "targets": [
            {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": []}]}"#;
        let (program, log) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }], "", "");
        let (runner_config, jin) = fake_config(&["app"], &program);
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let ting = ting_fake::Fake::default();
        tracer_fake::settle(&top, Some(state.as_path()));
        let runner = Swift::new(ctx, Some(&ting)).with_base(Some(commit.clone()));
        runner.list(&runner_config, "app").unwrap();
        if rebuild_fails {
            fs::write(top.join(source), "broken test A\n").unwrap();
            fs::write(top.join("fake-swift/build.sh"), "echo 'error: broken' >&2; exit 1\n").unwrap();
            ctx.evaluator.forget();
            tracer_fake::settle(&top, Some(state.as_path()));
            assert!(matches!(runner.list(&runner_config, "app"), Err(ListingError::Fatal(message)) if message.contains("error: broken")));
        }
        let builds = fs::read_to_string(&log).unwrap().lines().filter(|line| line.contains(" build --build-tests")).count();
        assert_eq!(builds, if rebuild_fails { 2 } else { 1 });
        drop(runner);
        assert_eq!(state.join("swift/cache/app").join(&commit).exists(), placed, "rebuild fails: {rebuild_fails}");
    }
}
