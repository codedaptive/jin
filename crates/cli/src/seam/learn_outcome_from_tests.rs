use super::learn_outcome_from::learn_outcome_from;
use crate::report::{Problem, Verdict};
use checks::{Check, Cover, Kind};
use procio::{RunReport, Unseen, UnseenWhy};
use receipts::{DurationWord, Verdict as R};
use runners::{CheckRun, LearnRun};
use std::path::Path;
use std::time::Duration;

fn learned(verdict: R, reason: &str, started: bool) -> LearnRun {
    LearnRun {
        run: CheckRun {
            outcome: receipts::Outcome { verdict, reason: reason.into(), exit_code: None },
            report: started.then_some(RunReport { outcome: procio::Outcome::Exited { code: 0 }, wall: Duration::from_millis(2600), cpu: None }),
            ..CheckRun::default()
        },
        left_out: vec![], ignored: vec![], unseen: vec![], read_error: None,
    }
}

#[test]
fn learn_outcome_from_preserves_learning_facts() {
    let mut check = Check::new("unit".into(), "sub/jin.toml".into(), vec!["test".into()], Kind::Command, Cover::Repository);
    check.line = 7;
    check.col = 9;
    let mut proven = learned(R::Proven, "", true);
    proven.left_out = vec!["data/a".into(), "data/st*r/a".into()];
    proven.ignored = vec!["data/b".into(), "data/c".into()];
    proven.unseen.push(Unseen { program: "/bin/sh".into(), why: UnseenWhy::Protected });
    proven.read_error = Some("sort failed".into());
    proven.run.moved_results = Some("/work/repo/.jin/moved-results/1/results.xml".into());
    let rows = [
        ("proven", proven, R::Proven, None, None, Some(3)),
        ("failed", learned(R::Failed, "tests failed", true), R::Failed, Some("tests failed"), None, Some(3)),
        ("flaky", learned(R::Flaky, "1 test passed on its rerun", true), R::Flaky, None, None, Some(3)),
        ("missing", learned(R::NotAvailable, "pytest", true), R::NotAvailable, Some("pytest"), Some("pytest"), Some(3)),
        ("not started", learned(R::Proven, "", false), R::Broken, Some("the run did not start"), None, None),
        ("not available not started", learned(R::NotAvailable, "pytest", false), R::NotAvailable, Some("pytest"), Some("pytest"), None),
    ];
    for (name, input, verdict, reason, missing, seconds) in rows {
        let rebuilt = name == "proven";
        let result = learn_outcome_from(&check, input, Path::new("/work/repo"), rebuilt);
        assert_eq!(result.rebuilt, rebuilt, "{name}: rebuilt");
        assert_eq!(result.report.verdict, Verdict::Receipt(verdict), "{name}: verdict");
        assert_eq!(result.report.reason.as_deref(), reason, "{name}: reason");
        assert_eq!(result.report.missing_tool.as_deref(), missing, "{name}: missing tool");
        assert_eq!(result.report.ran_seconds, seconds, "{name}: wall");
        assert_eq!(result.report.ran_duration, seconds.map(|_| DurationWord::Measured), "{name}: duration");
        if name == "proven" {
            assert_eq!(result.left_out, vec![Problem { file: "sub/jin.toml".into(), line: 7, col: 9, what: "check unit read data/a, which its cover leaves out".into(), fix: "add \"data/a\" to also".into() }, Problem { file: "sub/jin.toml".into(), line: 7, col: 9, what: "check unit read data/st*r/a, which its cover leaves out".into(), fix: "add \"data\" to also".into() }], "{name}: left out");
            assert_eq!(result.report.notes, vec!["read data/b, which its ignore takes out of the cover", "read data/c, which its ignore takes out of the cover"], "{name}: ignored");
            assert_eq!(result.unseen, vec![Unseen { program: "/bin/sh".into(), why: UnseenWhy::Protected }], "{name}: unseen");
            assert_eq!(result.read_error.as_deref(), Some("sort failed"), "{name}: read error");
            assert_eq!(result.report.moved_results.as_deref(), Some(".jin/moved-results/1/results.xml"), "{name}: moved");
        } else {
            assert_eq!(result.report.moved_results, None, "{name}: moved");
        }
    }
}
