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
            let (mut ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path(), "named");
            ctx.config.runners.push(cjin_cases::RunnerConfig {
                name: "python".into(), kind: "pytest".into(), roots: vec![".".into()], program: None,
            });
            let mut refused = cjin_discovery::Refused::default();
            if kept { refused.visited.push("python:".into()); }
            let sql = crate::context::unresolved_tests::watch_calls(&ctx);
            let events = |_| (Default::default(), false);
            let runners = crate::runners::Runners::for_listing(&ctx, &events, &NoTing);
            let (states, head) = match read {
                "states" => (Err(RunFault::Failed("4:states".into())), Ok(commit)),
                _ => (Ok(cjin_repo_git::Git.file_states(&ctx.repo.top).unwrap()), Err(RunFault::Failed("4:head".into()))),
            };
            let result = super::remember(
                &ctx, &refused, &crate::store_call::StoreCall::new(), &runners, (states, head), &|| false, &mut Vec::new(),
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
            let (mut ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path(), "named");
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
                &ctx, &refused, &crate::store_call::StoreCall::new(), &runners,
                (Ok(states), Ok(commit)), &|| launch_refused, &mut Vec::new(),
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
            assert_eq!(captured, vec![("init".into(), commit)], "{head}");
        });
        if row.is_err() { failed.push(head); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
