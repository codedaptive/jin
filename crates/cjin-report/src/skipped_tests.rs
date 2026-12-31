// codechi:test zut
use crate::{finish::exit_code, Ran, Report};
use cjin_cases::{TestCase, TestKind};

#[test]
fn skips_are_named_once_and_not_failures() {
    for (outcomes, ids, ran, exit) in [
        (vec!["pass"], vec![], 1, 0),
        (vec!["skipped", "skipped"], vec!["a", "b"], 0, 0),
        (vec!["skipped", "error"], vec!["a"], 1, 1),
    ] {
        let mut report = Report::default();
        for (id, outcome) in ["a", "b"].into_iter().zip(outcomes) {
            report.ran.push(Ran {
                case: TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() } },
                outcome: outcome.into(), seconds: Some(0.0), duration_ms: Some(0), file_duration_ms: None, result_id: id.into(),
                why_error: String::new(), reason: None, output: String::new(), rows: vec![], reads: vec![],
                compiled: Default::default(), why: vec![],
            });
        }
        report.exit = exit_code(&report);
        assert_eq!(report.exit, exit);
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(json["skipped"], serde_json::json!(ids));
        assert_eq!(json["ran"], ran);
        let text = report.text();
        let lines: Vec<_> = text.lines().filter(|l| l.starts_with("skipped ")).collect();
        if ids.is_empty() {
            assert!(!text.contains("skipped"));
        } else {
            assert_eq!(lines, [format!("skipped {}: {}", ids.len(), ids.join(", "))]);
            let last = text.lines().last().unwrap();
            assert!(last.contains(&format!(", {ran} ran,")) && !last.contains("skipped"), "{text}");
            assert!(!text.contains("ran skipped"));
        }
    }
}
