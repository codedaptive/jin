// codechi:test zit
use super::tests::NoTing;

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
