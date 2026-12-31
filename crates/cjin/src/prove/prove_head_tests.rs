// codechi:test zit
use crate::context::unresolved_tests::{corrupt_head, git_context, missing_head, watch_calls};
use crate::prove::{bound::Bound, ProveArgs};
use cjin_procedure::{DefaultBase, Proved};
use cjin_report::Report;

#[test]
fn prove_in_starts_with_the_repository_head() {
    let mut failed = Vec::new();
    for head in ["named", "commit missing", "git fails"] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let (ctx, commit) = git_context(top.path(), state.path());
            match head {
                "git fails" => corrupt_head(top.path()),
                "commit missing" => missing_head(top.path()),
                _ => {}
            }
            let sql = watch_calls(&ctx);
            let args = ProveArgs { level: "zut".into(), within: Some(std::time::Duration::ZERO), ..Default::default() };
            let bound = Bound::new(args.within, std::time::Instant::now());
            let mut report = Report::default();
            let mut proved = Proved::default();
            let result = super::prove_in(
                ctx, &args, &bound,
                ("main".into(), "0123456789abcdef0123456789abcdef01234567".into(), DefaultBase::None), &mut report, &mut proved,
            );
            let captured: Vec<(String, Option<String>)> = sql.prepare("SELECT kind, head FROM test_started_calls").unwrap()
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
            if head == "git fails" {
                let error = result.unwrap_err();
                let fault = cjin_cases::ToolFault::from_text(error.message());
                assert!(fault.is_some(), "{head}: {error:?}");
                assert_eq!(fault.unwrap().reason, "git", "{head}");
                assert!(cjin_cases::ToolFault::cause(error.message()).is_some_and(|cause| cause.contains("HEAD^{commit}")), "{head}: {error:?}");
                assert!(captured.is_empty(), "{head}: {captured:?}");
            } else if head == "commit missing" {
                assert_eq!(captured.first(), Some(&("prove".to_string(), None)), "{head}");
            } else {
                assert_eq!(captured.first(), Some(&("prove".to_string(), Some(commit.clone()))), "{head}");
            }
        });
        if row.is_err() { failed.push(head); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
