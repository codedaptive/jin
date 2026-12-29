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
            if kept { refused.visited.push("python:".into()); }
            let sql = crate::context::unresolved_tests::watch_calls(&ctx);
            let events = |_| (Default::default(), false);
            let runners = crate::runners::Runners::for_listing(&ctx, &events, &NoTing);
            let (states, head) = match read {
                "states" => (Err(RunFault::Failed("4:states".into())), Ok(Some(commit))),
                _ => (Ok(cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap()), Err(RunFault::Failed("4:head".into()))),
            };
            let result = super::remember(
                &ctx, (&refused, &store_memory::Memory::default()), &crate::store_call::StoreCall::new(), &runners,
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
            let events = |_| (Default::default(), false);
            let runners = RecordingRunners {
                listing: crate::runners::Runners::for_listing(&ctx, &events, &NoTing),
                checked_versions: AtomicBool::new(false),
            };
            let states = cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap();
            let result = super::remember(
                &ctx, (&refused, &store_memory::Memory::default()), &crate::store_call::StoreCall::new(), &runners,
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
            let refused = cjin_discovery::Refused { visited: ["python:".into()].into(), ..Default::default() };
            let sql = crate::context::unresolved_tests::watch_calls(&ctx);
            let events = |_| (Default::default(), false);
            let runners = crate::runners::Runners::for_listing(&ctx, &events, &NoTing);
            use cjin_repo::Repository as _;
            let states = cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap();
            let repo_head = cjin_repo_git::Git.head(&ctx.repo.top).unwrap();
            let result = super::remember(
                &ctx, (&refused, &store_memory::Memory::default()), &crate::store_call::StoreCall::new(), &runners,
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
fn remember_copies_only_failed_inventories_from_the_listing_store() {
    use cjin_repo::Repository as _;
    use cjin_rows::{Row, WT};
    use cjin_store::{Deadline, Inventories};
    use std::time::{Duration, Instant};

    let mut failed = Vec::new();
    for (label, kind, listing_failed, faulted, near_deadline, stored) in [
        ("failed listing", "pytest", true, false, false, true),
        ("good listing", "pytest", false, false, false, false),
        ("failed listing with one second left", "pytest", true, false, true, true),
        ("failed listing ended by tool-missing", "pytest", true, true, false, false),
        ("failed swift listing", "swift", true, false, false, false),
    ] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let (mut ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path());
            ctx.config.runners.push(cjin_cases::RunnerConfig {
                name: "python".into(), kind: kind.into(), roots: vec![".".into()], program: None,
            });
            let mut refused = cjin_discovery::Refused { visited: vec!["python:".into()], ..Default::default() };
            if faulted {
                refused.faulted.push(("python:".into(), "tool-missing".into()));
            }
            let mut store = store_memory::Memory::default();
            let reads = [Row::new(WT, "conftest.py", "abc")];
            if listing_failed {
                refused.seen.push("python:".into());
                refused.failed.push("python:".into());
                store.save_failed_inventory("python:", "key", &reads, "boom").unwrap();
            } else {
                store.save_inventory_needing("python:", "key", &reads, &["test_a.py::test_a".into()], &[], None).unwrap();
            }
            if near_deadline {
                let deadline = Deadline::new(Duration::from_secs(60));
                let t0 = Instant::now();
                deadline.spend(t0, t0 + Duration::from_secs(59));
                store = store.with_deadline(deadline);
            }
            let events = |_| (Default::default(), false);
            let runners = crate::runners::Runners::for_listing(&ctx, &events, &NoTing);
            let states = cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap();
            let call = crate::store_call::StoreCall::new();
            super::remember(
                &ctx, (&refused, &store), &call, &runners, (Ok(states), Ok(Some(commit))), &|| false, &mut Vec::new(),
            ).unwrap();
            let db = crate::store_opened::store_opened(&ctx, ccsrv_db::OpenMode::Write, &call).unwrap();
            let inventories = db.inventories_of("python:").unwrap();
            if stored {
                assert_eq!(inventories.len(), 1);
                assert_eq!(inventories[0].key, "key");
                assert_eq!(inventories[0].rows, [Row::new(WT, "conftest.py", "abc")]);
                assert_eq!(inventories[0].failure.as_deref(), Some("boom"));
            } else {
                assert!(inventories.is_empty());
            }
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn remember_keeps_nothing_when_the_copy_read_fails() {
    use cjin_repo::Repository as _;
    use cjin_rows::{Row, WT};
    use cjin_store::{Deadline, History, Inventories};
    use std::time::{Duration, Instant};

    let mut failed = Vec::new();
    for (label, spent, listings, inventories) in [
        ("copy read ok", false, 1, 1),
        ("copy read spent", true, 0, 0),
    ] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let (mut ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path());
            ctx.config.runners.push(cjin_cases::RunnerConfig {
                name: "python".into(), kind: "pytest".into(), roots: vec![".".into()], program: None,
            });
            let refused = cjin_discovery::Refused {
                visited: vec!["python:".into()], seen: vec!["python:".into()],
                failed: vec!["python:".into()], ..Default::default()
            };
            let mut store = store_memory::Memory::default();
            store.save_failed_inventory("python:", "key", &[Row::new(WT, "conftest.py", "abc")], "boom").unwrap();
            if spent {
                let deadline = Deadline::new(Duration::from_secs(60));
                let t0 = Instant::now();
                deadline.spend(t0, t0 + Duration::from_secs(60));
                store = store.with_deadline(deadline);
            }
            let events = |_| (Default::default(), false);
            let runners = crate::runners::Runners::for_listing(&ctx, &events, &NoTing);
            let states = cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap();
            let call = crate::store_call::StoreCall::new();
            let result = super::remember(
                &ctx, (&refused, &store), &call, &runners, (Ok(states), Ok(Some(commit))), &|| false, &mut Vec::new(),
            );
            if spent {
                match result {
                    Err(RunFault::Failed(text)) => {
                        assert!(text.starts_with("4:store not ready, nothing run: "), "{label}: {text}");
                        assert!(text.ends_with("\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{label}: {text}");
                    }
                    other => panic!("{label}: unexpected result {other:?}"),
                }
            } else {
                assert_eq!(result, Ok(()), "{label}");
            }
            let db = crate::store_opened::store_opened(&ctx, ccsrv_db::OpenMode::ReadOnly, &call).unwrap();
            assert_eq!(db.findings().unwrap().iter().filter(|(kind, _)| kind == "listing").count(), listings, "{label}");
            assert_eq!(db.inventories_of("python:").unwrap().len(), inventories, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
