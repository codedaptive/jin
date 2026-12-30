// codechi:test zit
mod stand_ins;

use cjin_report::StopKind as ReportStop;
use cjin_runner::{Ending, RunError};
use stand_ins::{id, Repo};
use std::time::Instant;

#[test]
fn launched_left_out_read_survives_a_later_stop() {
    let mut repo = Repo::new();
    let first = id("a/test_one.py");
    let second = id("a/test_three.py");
    repo.cargo_roots.clear();
    repo.outcomes.retain(|test, _| test == &first || test == &second);
    repo.states.insert("a/data.txt".into(), "1".into());
    repo.base.insert("a/data.txt".into(), "1".into());
    repo.sparse.push("a/data.txt".into());
    repo.errors.insert(first.clone(), RunError::from(Ending::LeftOut("a/data.txt".into(), Instant::now())));
    repo.errors.insert(second.clone(), RunError::from(Ending::Fatal("1:the test build failed".into())));

    let (report, result) = repo.prove("zut", Some("a"), false, true);
    let text = report.text();
    assert_eq!(*repo.started_cases.lock().unwrap(), [first.clone(), second], "{result:?}: {text}");
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.left_out, [(first, "a/data.txt".to_string())], "{text}");
    assert_eq!(report.stop_line.as_deref(), Some("the test build failed"), "{text}");
    assert!(report.stop_kind.contains(&ReportStop::Listing), "{text}");
    assert_eq!(report.exit, 1, "{text}");
}
