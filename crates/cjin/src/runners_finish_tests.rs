// codechi:test zit
use super::{Context, Runners};
use super::runners_tests::NoTing;
use std::collections::BTreeSet;

#[test]
fn finish_removes_the_swift_working_folder() {
    use cjin_procedure::Runners as _;
    use std::fs;

    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().join("repo");
    fs::create_dir(&top).unwrap();
    fs::write(top.join("Package.swift"), "").unwrap();
    let ctx = Context {
        evaluator: cjin_evaluator::Evaluator::new(&top),
        repo: cjin_repo::Repo { top, id: "test".into() },
        config: cjin_cases::JinConfig::default(),
        tracked: BTreeSet::new(),
        state_folder: tmp.path().join("state"),
        state: tmp.path().join("state/test"),
    };
    let config = cjin_cases::RunnerConfig {
        name: "swift".into(),
        kind: "swift".into(),
        roots: vec![cjin_cases::TestRoot::from("")],
        program: Some(tmp.path().join("missing-swift").to_str().unwrap().into()),
    };
    let events = |_| (Default::default(), false);
    let runners = Runners::for_listing(&ctx, &events, &NoTing);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(360);
    assert!(runners.runner("swift").list(&cjin_runner::ListingCall { runner: &config, root: "", end }).is_err());
    let mut work = fs::read_dir(ctx.state.join("swift/work")).unwrap();
    let package = work.next().unwrap().unwrap().path().join("+t");
    assert!(package.join("0").is_dir());
    runners.finish();
    assert!(fs::read_dir(package).unwrap().next().is_none());
}
