use super::broken_reply::broken_reply;
use crate::report::{CheckReport, Verdict};
use receipts::RunError;
use std::path::{Path, PathBuf};

#[test]
fn broken_reply_is_broken_with_no_count_and_names_the_moved_results_file() {
    let error = RunError::Run("the run's log cannot be read: x".into());
    let base = CheckReport { id: "unit".into(), ..CheckReport::default() };
    let rows: &[(&str, Option<&str>, Option<&str>)] = &[
        ("moved", Some("/repo/.jin/moved-results/17/results.xml"), Some(".jin/moved-results/17/results.xml")),
        ("nothing moved", None, None),
    ];
    for (name, moved, expected) in rows {
        let (report, count) = broken_reply(base.clone(), &error, moved.map(PathBuf::from), Path::new("/repo"));
        assert_eq!(report.verdict, Verdict::Receipt(receipts::Verdict::Broken), "{name}");
        assert_eq!(report.moved_results.as_deref(), *expected, "{name}");
        assert!(count.is_none(), "{name}");
        assert_eq!(report.id, "unit", "{name}");
    }
}
