// codechi:test zit
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use ccsrv_db::OpenMode;
use cjin_store::{Observations, RegistrationIndex, SavedRun};

#[test]
fn forget_in_starts_with_the_repository_head() {
    use cjin_repo::Repository as _;
    let mut failed = Vec::new();
    for head in ["named", "commit missing", "git fails"] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let (ctx, commit) = crate::context::unresolved_tests::git_context(top.path(), state.path());
            let db = cjin_store_db::open_store(
                &ctx.state_folder, ctx.name.as_deref().expect("fixture repository has a commit"),
                ctx.repo.id.as_deref().expect("fixture repository has a commit"), OpenMode::Write,
            ).unwrap();
            db.save_run(&SavedRun {
                test: "example", key: "key", rows: &[cjin_rows::Row::new("wt", "example.rs", "hash")],
                duration_ms: 1, platform: "test", outcome: "error", reason: None, output: "error", caller: "test", group: None,
            }).unwrap();
            drop(db);
            let sql = crate::context::unresolved_tests::watch_calls(&ctx);
            let states = cjin_repo_git::Git.file_states(top.path()).unwrap();
            match head {
                "git fails" => crate::context::unresolved_tests::corrupt_head(top.path()),
                "commit missing" => crate::context::unresolved_tests::missing_head(top.path()),
                _ => {}
            }
            let result = super::forget_in(ctx, &states, "example", "reason", &mut Default::default());
            let captured: Vec<(String, Option<String>)> = sql.prepare("SELECT kind, head FROM test_started_calls").unwrap()
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
            if head == "git fails" {
                let fault = result.unwrap_err();
                let error = fault.message();
                let fault = cjin_cases::ToolFault::from_text(error);
                assert!(fault.is_some(), "{head}: {error}");
                assert_eq!(fault.unwrap().reason, "git", "{head}");
                assert!(cjin_cases::ToolFault::cause(error).is_some_and(|cause| cause.contains("HEAD^{commit}")), "{head}: {error}");
                assert!(captured.is_empty(), "{head}: {captured:?}");
            } else if head == "commit missing" {
                assert_eq!(captured.first(), Some(&("forget".to_string(), None)), "{head}");
            } else {
                assert_eq!(result, Ok((Some(1), None)), "{head}");
                assert_eq!(captured, vec![("forget".into(), Some(commit))], "{head}");
            }
        });
        if row.is_err() { failed.push(head); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn forget_in_sets_up_rows_only_for_stored_registrations() {
    for (case, stored, expected) in [
        ("nothing stored", false, Ok((None, None))),
        ("registration stored", true, Err(cjin_runner::RunFault::Failed(unresolved_fault()))),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let unborn = tempfile::tempdir().unwrap();
        assert!(std::process::Command::new("git").current_dir(unborn.path()).args(["init", "-q"]).status().unwrap().success());
        let mut ctx = unresolved(temp.path());
        ctx.repo.top = unborn.path().into();
        let test = String::from("example");
        if stored {
            let id = ctx.repo.id.as_deref().expect("fixture repository has a commit");
            let db = cjin_store_db::open_store(&ctx.state_folder, id, id, OpenMode::Write).unwrap();
            db.save_run(&SavedRun {
                test: &test, key: "key", rows: &[cjin_rows::Row::new("wt", "example.rs", "hash")],
                duration_ms: 1, platform: "test", outcome: "error", reason: None, output: "error", caller: "test", group: None,
            }).unwrap();
            let registrations = db.registrations_of(std::slice::from_ref(&test)).unwrap();
            assert!(registrations.by_test.get(&test).is_some_and(|keys| keys.contains_key("key")), "{case}");
        }
        let mut report = cjin_report::Report::default();
        let result = super::forget_in(ctx, &Default::default(), &test, &String::from("reason"), &mut report);
        assert_eq!(result, expected, "{case}");
        assert!(report.findings.is_empty(), "{case}: {:?}", report.findings);
    }
}
