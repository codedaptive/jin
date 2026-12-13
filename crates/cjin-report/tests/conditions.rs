use cjin_cases::{TestCase, TestKind};
use cjin_report::{Answer, Feedback, Ran, Report};
#[test]
fn deep_warning_and_optional_recommendation() {
    let mut f = Feedback { kind: "deep".into(), nature: "long".into(), tests: vec!["t".into()], recommendation: None };
    assert!(f.text().starts_with("code slop warning: test too deep."));
    assert!(f.json()["recommendation"].is_null());
    f.recommendation = Some("split".into());
    assert!(f.text().ends_with("recommendation: split"));
    assert_eq!(f.json()["tests"][0], "t");
}
#[test]
fn report_distinguishes_ran_from_disputed_answers() {
    let case = |id: &str| TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } };
    let ran = Ran {
        case: case("b"),
        outcome: "fail".into(),
        seconds: 1.,
        why_error: String::new(),
        output: "bad".into(),
        result_id: "2".into(),
        rows: vec![],
        why: vec![],
        duration_ms: 1000,
    };
    let r = Report {
        exit: 1,
        inventory: 2,
        answered: vec![(case("a"), Answer { outcome: "disputed".into(), result_id: "1".into() })],
        ran: vec![ran],
        remaining: 0,
        refusal: None,
        findings: vec![],
        feedback: vec![],
    };
    let json: serde_json::Value = serde_json::from_str(&r.json()).unwrap();
    assert_eq!(json["tests"][0]["disputed"], true);
    assert_eq!(json["tests"][1]["answered"], false);
    assert!(r.text().contains("    bad"));
    assert!(r.text().ends_with("2 tests: 1 answered, 1 ran, 0 remaining. exit 1"));
}
