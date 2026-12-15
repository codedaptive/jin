// codechi:test zut
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Answer, Feedback, Ran, Report};
#[test]
fn feedback_names_its_nature_and_an_optional_recommendation() {
    let mut f = Feedback {
        kind: "deep".into(),
        nature: "long".into(),
        tests: vec!["t".into()],
        recommendation: None,
    };
    assert_eq!(f.text(), "inefficient tests detected: long");
    assert!(f.json()["recommendation"].is_null());
    f.recommendation = Some("split".into());
    assert!(f.text().ends_with("recommendation: split"));
    assert_eq!(f.json()["tests"][0], "t");
}
#[test]
fn report_distinguishes_ran_from_disputed_answers() {
    let case = |id: &str| TestCase {
        id: id.into(),
        runner: "p".into(),
        kind: TestKind::Pytest { node: id.into() },
    };
    let ran = Ran {
        case: case("b"),
        outcome: "fail".into(),
        seconds: 1.,
        why_error: String::new(),
        output: "bad".into(),
        result_id: "2".into(),
        rows: vec![],
        why: vec!["src/lib.rs".into()],
        duration_ms: 1000,
    };
    let r = Report {
        exit: 1,
        inventory: 2,
        answered: vec![(
            case("a"),
            Answer {
                outcome: "disputed".into(),
                result_id: "1".into(),
                message: "child failed".into(),
            },
        )],
        ran: vec![ran],
        remaining: 0,
        refusal: None,
        findings: vec![],
        ..Default::default()
    };
    let json: serde_json::Value = serde_json::from_str(&r.json()).unwrap();
    assert_eq!(json["tests"][0]["disputed"], true);
    assert_eq!(json["tests"][1]["answered"], false);
    assert_eq!(json["tests"][0]["why"], serde_json::json!([]));
    assert_eq!(json["tests"][1]["why"], serde_json::json!(["src/lib.rs"]));
    assert!(json.get("batches").is_none());
    assert_eq!(json["tests"][0]["message"], "child failed");
    assert_eq!(json["tests"][1]["message"], "bad");
    assert!(r.text().contains("    child failed"));
    assert!(r.text().contains("    bad"));
    assert!(r.text().ends_with("2 tests: 1 answered, 1 ran, 0 remaining. exit 1"));
}

#[test]
fn tracer_faults_then_refusals_then_work_then_failures_then_success() {
    use cjin_report::finish::exit_code;
    let mut report = Report::default();
    assert_eq!(exit_code(&report, false), 0);
    let case = TestCase {
        id: "p:x".into(),
        runner: "p".into(),
        kind: TestKind::Pytest { node: "x".into() },
    };
    report.answered.push((case, Answer { outcome: "fail".into(), result_id: "r".into(), message: String::new() }));
    assert_eq!(exit_code(&report, false), 1);
    report.remaining = 1;
    assert_eq!(exit_code(&report, false), 5);
    report.refusal = Some("unseen".into());
    assert_eq!(exit_code(&report, false), 3);
    assert_eq!(exit_code(&report, true), 4);
    report.answered.clear();
    assert_eq!(exit_code(&report, false), 3);
    assert_eq!(exit_code(&report, true), 4);
}

#[test]
fn changed_files_orders_by_count_then_name_and_limits_to_ten() {
    let case = TestCase {
        id: "p:x".into(),
        runner: "p".into(),
        kind: TestKind::Pytest { node: "x".into() },
    };
    let inputs = ('a'..='k').map(|c| c.to_string()).collect();
    let counts = cjin_report::finish::file_counts(&[(case.clone(), inputs), (case, vec!["k".into()])]);
    assert_eq!(counts.len(), 11);
    let list = cjin_report::finish::changed_files(&counts);
    assert_eq!(list, "k (2), a (1), b (1), c (1), d (1), e (1), f (1), g (1), h (1), i (1)");
}

#[test]
fn refusal_keeps_counts_findings_and_tests_without_a_result() {
    let case = TestCase {
        id: "p:t".into(),
        runner: "p".into(),
        kind: TestKind::Pytest { node: "t".into() },
    };
    let report = Report {
        exit: 3,
        inventory: 1,
        remaining: 1,
        pending: vec![(case, vec!["new test".into()])],
        refusal: Some("cannot proceed".into()),
        findings: vec!["one finding".into()],
        ..Default::default()
    };
    let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "exit": 3, "inventory": 1, "answered": 0, "ran": 0, "remaining": 1,
            "tests": [{"test": "p:t", "outcome": "unproven", "result_id": null, "answered": false,
                       "disputed": false, "seconds": 0.0, "why": ["new test"]}],
            "refusal": "cannot proceed", "findings": ["one finding"], "feedback": [],
            "receipts": [], "not_run": [], "planned": []
        })
    );
}

#[test]
fn batch_size_time_count_and_files_are_in_the_json() {
    let batches = cjin_report::Batches {
        tests: 11,
        minutes: 5.5,
        count: 2,
        files: [("shared.rs".into(), 11)].into(),
    };
    let report = Report {
        exit: 5,
        batches: Some(batches),
        ..Default::default()
    };
    let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
    assert_eq!(
        value["batches"],
        serde_json::json!({"tests":11, "minutes":5.5, "count":2, "files":{"shared.rs":11}})
    );
}

#[test]
fn text_says_what_ran_then_what_was_answered_then_what_did_not_run_then_what_was_refused() {
    let case = |id: &str| TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } };
    let ran = cjin_report::Ran {
        case: case("p:ran"), outcome: "pass".into(), why_error: String::new(), seconds: 0.1, result_id: "1".into(),
        output: String::new(), rows: vec![], why: vec![], duration_ms: 100,
    };
    let answer = cjin_report::Answer { outcome: "pass".into(), result_id: "2".into(), message: String::new() };
    let report = Report {
        ran: vec![ran],
        answered: vec![(case("p:answered"), answer)],
        receipts: vec!["zone:a zut: receipt 0123 holds.".into()],
        planned: vec!["zone:a zit: the tests in t.py (reached from the change)".into()],
        not_run: vec!["zone:a zit: not run; zut did not hold in zone:a (1 did not pass).".into()],
        refusal: Some("a.py declares no level.".into()),
        ..Default::default()
    };
    let text = report.text();
    let order = ["ran pass", "held zone:a zut", "answered pass p:answered", "would run zone:a zit", "not run: zone:a zit", "refused: a.py"];
    let at: Vec<usize> = order.iter().map(|line| text.find(line).unwrap_or_else(|| panic!("{line}: {text}"))).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{text}");
    let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
    assert_eq!(value["receipts"], serde_json::json!(["zone:a zut: receipt 0123 holds."]));
    assert_eq!(value["not_run"].as_array().unwrap().len(), 1);
}
