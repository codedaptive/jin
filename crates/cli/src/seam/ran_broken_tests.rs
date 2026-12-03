use super::ran_broken::ran_broken;
use crate::report::{CheckReport, Verdict};
use receipts::RunError;
use std::path::Path;

#[test]
fn ran_broken_is_broken_with_why_and_names_a_moved_results_file() {
    let error = RunError::Run("the run's log cannot be read: x".into());
    let base = CheckReport { id: "unit".into(), ..CheckReport::default() };
    let rows: &[(&str, Option<&str>, Option<&str>)] = &[
        ("moved", Some("/repo/.jin/moved-results/17/results.xml"), Some(".jin/moved-results/17/results.xml")),
        ("nothing moved", None, None),
    ];
    for (name, moved, expected) in rows {
        let report = ran_broken(base.clone(), &error, moved.map(Path::new), Path::new("/repo"));
        assert_eq!(report.verdict, Verdict::Receipt(receipts::Verdict::Broken), "{name}");
        assert_eq!(report.reason.as_deref(), Some("the run did not finish: the run's log cannot be read: x"), "{name}");
        assert_eq!(report.moved_results.as_deref(), *expected, "{name}");
        assert_eq!(report.id, "unit", "{name}");
    }
}
