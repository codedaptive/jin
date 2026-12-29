// codechi:test zit
use super::tests::NoTing;
use cjin_runner::RunFault;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn remember_ends_on_a_failed_read_only_when_a_listing_is_kept() {
    use cjin_repo::Repository as _;
    let mut failed = Vec::new();
    for (read, kept, expected) in [
        ("states", true, Err(RunFault::Failed("4:states".into()))),
        ("states", false, Ok(())),
        ("head", true, Err(RunFault::Failed("4:head".into()))),
        ("head", false, Ok(())),
    ] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let (mut ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path());
            ctx.config.runners.push(cjin_cases::RunnerConfig {
                name: "python".into(), kind: "pytest".into(), roots: vec![".".into()], program: None,
            });
            let mut refused = cjin_discovery::Refused::default();
            if kept { refused.visited.push("python:.".into()); }
            let sql = crate::context::unresolved_tests::watch_calls(&ctx);
            let events = |_| cjin_rows::WatchedChanges::default();
            let runners = crate::runners::Runners::for_listing(&ctx, &events, &NoTing);
            let (states, head) = match read {
                "states" => (Err(RunFault::Failed("4:states".into())), Ok(Some(commit))),
                _ => (Ok(cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap()), Err(RunFault::Failed("4:head".into()))),
            };
            let result = super::remember(
                &ctx, &refused, &crate::store_call::StoreCall::new(), &runners,
                (states, head), &|| false, &mut Vec::new(),
            );
            assert_eq!(result, expected, "{read} kept={kept}");
            let calls: i64 = sql.query_row("SELECT count(*) FROM test_started_calls", [], |row| row.get(0)).unwrap();
            assert_eq!(calls, 0, "{read} kept={kept}");
        });
        if row.is_err() { failed.push((read, kept)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

struct RecordingRunners<'a> {
    listing: crate::runners::Runners<'a>,
    checked_versions: AtomicBool,
}

impl cjin_procedure::Runners for RecordingRunners<'_> {
    fn versions(&self, _: &cjin_cases::RunnerConfig, _: &str) -> Option<Vec<(String, String)>> {
        self.checked_versions.store(true, Ordering::SeqCst);
        None
    }

    fn runner(&self, kind: &str) -> &dyn cjin_runner::Runner {
        self.listing.runner(kind)
    }
}

#[test]
fn remember_skips_the_prune_after_a_stop_the_listing_met() {
    use cjin_repo::Repository as _;
    let mut failed = Vec::new();
    for (label, stopped, launch_refused, expect_versions) in [
        ("stopped", Some(("python:b".into(), "listing stopped".into(), cjin_runner::StopKind::Ended)), false, false),
        ("launch refused", None, true, false),
        ("finished", None, false, true),
    ] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let (mut ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path());
            ctx.config.runners.push(cjin_cases::RunnerConfig {
                name: "python".into(), kind: "pytest".into(), program: None,
                roots: vec![cjin_cases::TestRoot { path: ".".into(), failed: None }, "b".into()],
            });
            let refused = cjin_discovery::Refused {
                visited: vec!["python:.".into(), "python:b".into()], stopped, ..Default::default()
            };
            let sql = crate::context::unresolved_tests::watch_calls(&ctx);
            let events = |_| cjin_rows::WatchedChanges::default();
            let runners = RecordingRunners {
                listing: crate::runners::Runners::for_listing(&ctx, &events, &NoTing),
                checked_versions: AtomicBool::new(false),
            };
            let states = cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap();
            let result = super::remember(
                &ctx, &refused, &crate::store_call::StoreCall::new(), &runners,
                (Ok(states), Ok(Some(commit))), &|| launch_refused, &mut Vec::new(),
            );
            assert_eq!(result, Ok(()), "{label}");
            let calls: i64 = sql.query_row("SELECT count(*) FROM test_started_calls", [], |row| row.get(0)).unwrap();
            assert_eq!(calls, 1, "{label}");
            assert_eq!(runners.checked_versions.load(Ordering::SeqCst), expect_versions, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn remember_starts_the_call_with_the_head_it_is_given() {
    let mut failed = Vec::new();
    for head in ["named"] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let (mut ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path());
            ctx.config.runners.push(cjin_cases::RunnerConfig {
                name: "python".into(), kind: "pytest".into(), roots: vec![".".into()], program: None,
            });
            let refused = cjin_discovery::Refused { visited: ["python:.".into()].into(), ..Default::default() };
            let sql = crate::context::unresolved_tests::watch_calls(&ctx);
            let events = |_| cjin_rows::WatchedChanges::default();
            let runners = crate::runners::Runners::for_listing(&ctx, &events, &NoTing);
            use cjin_repo::Repository as _;
            let states = cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap();
            let repo_head = cjin_repo_git::Git.head(&ctx.repo.top).unwrap();
            let result = super::remember(
                &ctx, &refused, &crate::store_call::StoreCall::new(), &runners,
                (Ok(states), Ok(repo_head)), &|| false, &mut Vec::new(),
            );
            assert_eq!(result, Ok(()), "{head}");
            let captured: Vec<(String, Option<String>)> = sql.prepare("SELECT kind, head FROM test_started_calls").unwrap()
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
            assert_eq!(captured, vec![("init".into(), Some(commit))], "{head}");
        });
        if row.is_err() { failed.push(head); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn remember_stores_the_failed_inventories_of_kept_sources() {
    use cjin_repo::Repository as _;
    use cjin_rows::{Row, WT};
    use cjin_store::Inventories as _;

    let mut failed = Vec::new();
    for (label, kind, faulted, stopped, good, stored) in [
        ("failed pytest listing kept", "pytest", false, false, false, true),
        ("tool fault", "pytest", true, false, false, false),
        ("swift", "swift", false, false, false, false),
        ("stopped", "pytest", false, true, false, false),
        ("good listing", "pytest", false, false, true, false),
    ] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let (mut ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path());
            ctx.config.runners.push(cjin_cases::RunnerConfig {
                name: "python".into(), kind: kind.into(), roots: vec![".".into()], program: None,
            });
            let mut refused = cjin_discovery::Refused { visited: vec!["python:.".into()], ..Default::default() };
            if !good {
                refused.seen.push("python:.".into());
                refused.failed.push("python:.".into());
                refused.failed_inventories.push(cjin_discovery::FailedInventory {
                    source: "python:.".into(), key: "key".into(),
                    rows: vec![Row::new(WT, "conftest.py", "abc")], failure: "boom".into(),
                });
            }
            if faulted {
                refused.faulted.push(("python:.".into(), "tool-missing".into()));
            }
            if stopped {
                refused.stopped = Some(("python:.".into(), "listing stopped".into(), cjin_runner::StopKind::Ended));
            }
            let call = crate::store_call::StoreCall::new();
            drop(crate::store_opened::store_opened(&ctx, ccsrv_db::OpenMode::Write, &call).unwrap());
            let events = |_| cjin_rows::WatchedChanges::default();
            let runners = crate::runners::Runners::for_listing(&ctx, &events, &NoTing);
            let states = cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap();
            let result = super::remember(
                &ctx, &refused, &call, &runners,
                (Ok(states), Ok(Some(commit))), &|| false, &mut Vec::new(),
            );
            assert_eq!(result, Ok(()), "{label}");
            let db = crate::store_opened::store_opened(&ctx, ccsrv_db::OpenMode::ReadOnly, &call).unwrap();
            let inventories = db.inventories_of("python:.").unwrap();
            if stored {
                assert_eq!(inventories.len(), 1, "{label}");
                assert_eq!(inventories[0].key, "key", "{label}");
                assert_eq!(inventories[0].rows, [Row::new(WT, "conftest.py", "abc")], "{label}");
                assert_eq!(inventories[0].failure.as_deref(), Some("boom"), "{label}");
            } else {
                assert!(inventories.is_empty(), "{label}");
            }
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
