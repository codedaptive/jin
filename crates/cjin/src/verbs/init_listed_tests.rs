// codechi:test zit
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, TestListing, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

struct NoTing;

impl Ting for NoTing {
    fn ready(&self) -> Result<(), NotReady> { panic!("Ting must not be called") }
    fn await_ready(&self, _: Instant, _: &BTreeSet<String>) -> Result<(), NotReady> { panic!("Ting must not be called") }
    fn check_fresh(&self, _: Instant, _: &BTreeSet<String>) -> Result<(), TingError> { panic!("Ting must not be called") }
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { panic!("Ting must not be called") }
    fn test_listing(&self, _: &BTreeSet<String>) -> Result<TestListing, TingError> { panic!("Ting must not be called") }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { panic!("Ting must not be called") }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { panic!("Ting must not be called") }
    fn dependents(&self, _: &[String], _: &[String]) -> Result<Reach, TingError> { panic!("Ting must not be called") }
    fn declared(&self, _: &str) -> Result<Result<Vec<Declaration>, NotReady>, TingError> { panic!("Ting must not be called") }
    fn declared_all(&self, _: &[String], _: &str, _: Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        panic!("Ting must not be called")
    }
    fn mentioned_all(&self, _: &[String], _: &str, _: Instant) -> Result<BTreeMap<String, Result<Vec<String>, NotReady>>, TingError> {
        panic!("Ting must not be called")
    }
}

#[test]
fn remember_starts_with_the_repository_head() {
    let mut failed = Vec::new();
    for head in ["named", "unborn"] {
        let row = std::panic::catch_unwind(|| {
        let top = tempfile::tempdir().unwrap();
        let state = tempfile::tempdir().unwrap();
        let (mut ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path(), head);
        ctx.config.runners.push(cjin_cases::RunnerConfig {
            name: "python".into(), kind: "pytest".into(), roots: vec![".".into()], program: None,
        });
        let refused = cjin_discovery::Refused { visited: ["python:".into()].into(), ..Default::default() };
        let sql = crate::context::unresolved_tests::watch_calls(&ctx);
        let events = |_| (Default::default(), false);
        let runners = crate::runners::Runners::for_listing(&ctx, &events, &NoTing);
        let result = super::remember(&ctx, &refused, &crate::store_call::StoreCall::new(), &runners, &mut Vec::new());
        assert_eq!(result, Ok(()), "{head}");
        let captured: Vec<(String, Option<String>)> = sql.prepare("SELECT kind, head FROM test_started_calls").unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(captured, vec![("init".into(), commit)], "{head}");
        });
        if row.is_err() { failed.push(head); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn listed_in_stops_before_listing_an_unresolved_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for case in ["unresolved worktree"] {
        let result = super::listed_in(unresolved(temp.path()), &NoTing, &BTreeSet::new(), &mut Vec::new());
        assert_eq!(result, Err(unresolved_fault()), "{case}");
    }
}
