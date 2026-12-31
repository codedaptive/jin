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
        seconds: Some(1.),
        why_error: String::new(), reason: None,
        output: "bad".into(),
        result_id: "2".into(),
        rows: vec![],
        reads: vec![],
        compiled: Default::default(),
        why: vec!["src/lib.rs".into()],
        duration_ms: Some(1000), file_duration_ms: None,
    };
    let r = Report {
        exit: 1,
        inventory: 2,
        answered: vec![(
            case("a"),
            Answer {
                outcome: "disputed".into(),
                reason: None,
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
fn reports_bound_only_failure_messages_in_both_formats() {
    let case = |id: &str| TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } };
    let output = format!("  {}{}", "a\n".repeat(10), "b\n".repeat(50));
    let message = format!("10 earlier lines (20 bytes) not shown\n{}b", "b\n".repeat(49));
    let indented = format!("    10 earlier lines (20 bytes) not shown{}", "\n    b".repeat(50));
    for (source, outcome, expected, lines) in [
        ("ran", "fail", Some(&message), indented.as_str()),
        ("answered", "fail", Some(&message), indented.as_str()),
        ("ran", "pass", None, ""),
        ("answered", "pass", None, ""),
        ("ran", "unproven", None, indented.as_str()),
        ("answered", "unproven", None, indented.as_str()),
        ("pending", "unproven", None, ""),
    ] {
        let mut report = Report::default();
        match source {
            "ran" => report.ran.push(Ran {
                case: case(source), outcome: outcome.into(), output: output.clone(), result_id: "1".into(),
                why_error: String::new(), reason: None, seconds: Some(0.), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: Some(0), file_duration_ms: None,
            }),
            "answered" => report.answered.push((case(source), Answer {
                outcome: outcome.into(), reason: None, result_id: "2".into(), message: output.clone(),
            })),
            _ => report.pending.push((case(source), vec![])),
        }
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(json["tests"][0].get("message").cloned(), expected.map(|s| serde_json::json!(s)), "{source} {outcome}");
        let text = report.text();
        let body = text.lines().filter(|l| l.starts_with(' ')).collect::<Vec<_>>().join("\n");
        assert_eq!(body, lines, "{source} {outcome}");
    }
}

#[test]
fn bounds_the_display_suffix_by_lines_and_bytes() {
    let fifty = format!("{}end", "y\r\n".repeat(49));
    let wide = "x".repeat(4000);
    let aligned = format!("{}\n{}", "d".repeat(16000), "e".repeat(383));
    for (name, input, notice, shown) in [
        ("short", "a\r\nb".into(), "", "a\r\nb".into()),
        ("50 lines", fifty.clone(), "", fifty.clone()),
        ("16 KiB", "z".repeat(16384), "", "z".repeat(16384)),
        ("16 KiB at line start", format!("{}\n{aligned}", "c".repeat(1000)),
         "1 earlier line (1,001 bytes) not shown\n", aligned),
        ("120 lines", format!("{}{fifty}", "x\n".repeat(70)),
         "70 earlier lines (140 bytes) not shown\n", fifty.clone()),
        ("whole lines", [wide.as_str(); 10].join("\n"),
         "6 earlier lines (24,006 bytes) not shown\n", [wide.as_str(); 4].join("\n")),
        ("UTF-8", format!("{}!", "é".repeat(8193)),
         "0 earlier lines (4 bytes) not shown\n", format!("{}!", "é".repeat(8191))),
        ("thousands", format!("{}{fifty}", "x\n".repeat(1234)),
         "1,234 earlier lines (2,468 bytes) not shown\n", fifty.clone()),
        ("single line", format!("x\r\n{fifty}"), "1 earlier line (3 bytes) not shown\n", fifty),
        ("single byte", "x".repeat(16385), "0 earlier lines (1 byte) not shown\n", "x".repeat(16384)),
    ] {
        let mut report = Report::default();
        report.ran.push(Ran {
            case: TestCase { id: name.into(), runner: "p".into(), kind: TestKind::Pytest { node: name.into() } },
            outcome: "fail".into(), output: input, result_id: "1".into(), why_error: String::new(), reason: None,
            seconds: Some(0.), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
        });
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(json["tests"][0]["message"], format!("{notice}{shown}"), "{name}");
    }
}

#[test]
fn a_failure_then_a_fault_then_work_left_then_success() {
    use cjin_report::finish::exit_code;
    for (name, failure, refusal, fault, remaining, unknown, expected) in [
        ("success", false, false, false, 0, false, 0),
        ("work left", false, false, false, 1, false, 5),
        ("tests not yet known", false, false, false, 0, true, 5),
        ("failure", true, false, false, 0, false, 1),
        ("failure outranks work left", true, false, false, 1, true, 1),
        ("failure outranks a refusal", true, true, false, 1, false, 1),
        ("failure outranks a fault", true, false, true, 0, false, 1),
        ("ran failure", true, false, false, 0, false, 1),
        ("refusal", false, true, false, 0, false, 4),
        ("fault", false, false, true, 0, false, 4),
        ("fault outranks work left", false, false, true, 1, true, 4),
        ("refusal outranks work left", false, true, false, 1, true, 4),
        ("early fault outranks tests not yet known", false, false, true, 0, true, 4),
        ("late fault with tests not yet known", false, false, true, 0, true, 5),
        ("late fault with no work left", false, false, true, 0, false, 4),
    ] {
        let mut report = Report { remaining, total_unknown: unknown, ..Default::default() };
        if failure {
            let case = TestCase { id: "p:x".into(), runner: "p".into(), kind: TestKind::Pytest { node: "x".into() } };
            if name == "ran failure" {
                report.ran.push(Ran { case, outcome: "fail".into(), why_error: String::new(), reason: None, seconds: Some(0.), result_id: "r".into(),
                    output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None });
            } else {
                report.answered.push((case, Answer { outcome: "fail".into(), reason: None, result_id: "r".into(), message: String::new() }));
            }
        }
        report.refusal = refusal.then(|| "unseen".into());
        if fault {
            let fault = cjin_cases::ToolFault::new("git", "run git");
            if matches!(name, "late fault with tests not yet known" | "late fault with no work left") {
                report.add_late_fault(cjin_report::LateFault { fault, met: std::time::Instant::now() });
            } else {
                report.add_fault(fault);
            }
        }
        assert_eq!(exit_code(&report), expected, "{name}");
    }
}

#[test]
fn report_fault_is_last_in_text_and_structured_in_json() {
    let git = cjin_cases::ToolFault::new("git", "run git");
    let usage = cjin_cases::ToolFault::new("usage", "cjin prove --level zut");
    let git_line = "tool fault: git; slower path: run git";
    let git_json = serde_json::json!({"reason": "git", "slower_path": "run git"});
    for (name, faults, expected_lines, expected_json) in [
        ("fault", vec![git.clone()], vec![git_line], git_json.clone()),
        ("two", vec![git.clone(), usage], vec!["tool fault: usage; slower path: cjin prove --level zut", git_line], git_json.clone()),
        ("duplicate", vec![git.clone(), git], vec![git_line], git_json),
        ("none", vec![], vec![], serde_json::Value::Null),
    ] {
        let mut report = Report { exit: if name == "none" { 0 } else { 4 }, ..Report::default() };
        for fault in faults {
            report.add_fault(fault);
        }
        let text = report.text();
        let mut lines = text.lines();
        let summary = if name == "none" { "0 tests: 0 answered, 0 ran, 0 remaining. exit 0" } else { "0 tests: 0 answered, 0 ran, 0 remaining. exit 4" };
        assert_eq!(lines.next(), Some(summary), "{name}");
        assert_eq!(lines.collect::<Vec<_>>(), expected_lines, "{name}");
        let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(value.get("fault"), Some(&expected_json), "{name}");
    }
}

#[test]
fn refusal_keeps_counts_findings_and_tests_without_a_result() {
    let case = TestCase {
        id: "p:t".into(),
        runner: "p".into(),
        kind: TestKind::Pytest { node: "t".into() },
    };
    let report = Report {
        exit: 4,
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
            "exit": 4, "inventory": 1, "answered": 0, "ran": 0, "skipped": [], "remaining": 1,
            "tests": [{"test": "p:t", "outcome": "unproven", "result_id": null, "answered": false,
                       "disputed": false, "seconds": null, "why": ["new test"]}],
            "refusal": "cannot proceed", "fault": null, "findings": ["one finding"], "feedback": [],
            "receipts": [], "not_run": [], "left_out": [], "planned": [], "size": null, "wide": null,
            "check_deadline": null, "stop_line": null, "work_stopped": null, "set_aside": null,
            "default_base": null
        })
    );
}

#[test]
fn sparse_picks_are_named_in_order_without_results_or_an_error() {
    use serde_json::json;
    let picks = vec![
        ("p:z".into(), "data/x".into()), ("a.py".into(), "a.py".into()),
        ("p:b".into(), "data/x".into()), ("p:c".into(), "data/y".into()),
    ];
    let lines = "left out p:z: this folder does not hold data/x\n\
                 left out a.py: this folder does not hold a.py\n\
                 left out p:b: this folder does not hold data/x\n\
                 left out p:c: this folder does not hold data/y\n";
    let entries = json!([
        {"test":"p:z", "path":"data/x"}, {"test":"a.py", "path":"a.py"},
        {"test":"p:b", "path":"data/x"}, {"test":"p:c", "path":"data/y"}
    ]);
    for (plan, left_out, expected, summary, array) in [
        (false, vec![], "", "0 tests: 0 answered, 0 ran, 0 remaining. exit 0", json!([])),
        (false, picks.clone(), lines, "4 tests: 0 answered, 0 ran, 0 remaining, 4 left out. exit 0", entries.clone()),
        (true, picks, lines, "plan: nothing was listed, run or written; nothing would run. exit 0", entries),
    ] {
        let report = Report { plan, inventory: left_out.len(), left_out, ..Report::default() };
        assert_eq!(report.text(), format!("{expected}{summary}"));
        let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(value["left_out"], array, "{summary}");
        assert_eq!(value["tests"], json!([]), "{summary}");
        assert_eq!(cjin_report::finish::exit_code(&report), 0, "{summary}");
    }
}

#[test]
fn default_base_in_text_and_json() {
    let fork = "no upstream: taken against the fork point from develop (abc1234); give --base <rev> to take another";
    let head = "no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work";
    let size = "size: this proof runs 3 tests.";
    let summary = "0 tests: 0 answered, 0 ran, 0 remaining. exit 0";
    let plan_summary = "plan: nothing was listed, run or written; how many tests would run is the size line's to say. exit 0";
    let mut fault = Report { exit: 4, size: Some(size.into()), default_base: Some(fork.into()), ..Report::default() };
    fault.add_fault(cjin_cases::ToolFault::new("git", "run git"));
    for (name, report, expected, line) in [
        ("fork", Report { size: Some(size.into()), default_base: Some(fork.into()), ..Report::default() }, vec![size, fork, summary, fork], Some(fork)),
        ("head", Report { size: Some(size.into()), default_base: Some(head.into()), ..Report::default() }, vec![size, head, summary, head], Some(head)),
        ("given base or upstream", Report { size: Some(size.into()), ..Report::default() }, vec![size, summary], None),
        ("fault", fault, vec![size, fork, "0 tests: 0 answered, 0 ran, 0 remaining. exit 4", fork, "tool fault: git; slower path: run git"], Some(fork)),
        ("stop", Report { exit: 1, size: Some(size.into()), default_base: Some(head.into()), stop_line: Some("x failed".into()), ..Report::default() }, vec![size, head, "0 tests: 0 answered, 0 ran, 0 remaining. exit 1", head, "x failed"], Some(head)),
        ("no size", Report { default_base: Some(fork.into()), ..Report::default() }, vec![summary, fork], Some(fork)),
        ("plan", Report { plan: true, size: Some(size.into()), default_base: Some(head.into()), ..Report::default() }, vec![size, head, plan_summary, head], Some(head)),
    ] {
        assert_eq!(report.text().lines().collect::<Vec<_>>(), expected, "{name}");
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(json.get("default_base"), Some(&serde_json::json!(line)), "{name}");
    }
}

#[test]
fn the_size_comes_first_in_the_text_and_is_in_the_json() {
    let report = Report { size: Some("size: this proof runs 3 tests.".into()), ..Default::default() };
    assert!(report.text().starts_with("size: this proof runs 3 tests.\n"), "{}", report.text());
    let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
    assert_eq!(value["size"], "size: this proof runs 3 tests.");
}

#[test]
fn text_says_what_ran_then_what_was_answered_then_what_did_not_run_then_what_was_refused() {
    let case = |id: &str| TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } };
    let ran = cjin_report::Ran {
        case: case("p:ran"), outcome: "pass".into(), why_error: String::new(), reason: None, seconds: Some(0.1), result_id: "1".into(),
        output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(100), file_duration_ms: None,
    };
    let answer = cjin_report::Answer { outcome: "pass".into(), reason: None, result_id: "2".into(), message: String::new() };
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

/// Ruling 68: a plan that would run the tests of 12 files never heads or ends with "0 tests": nothing is counted that
/// is not known.
#[test]
fn r68_a_plan_report_ends_without_a_count_it_does_not_know() {
    let report = Report {
        plan: true,
        size: Some("size: how many tests this proof would run is not yet known: ...".into()),
        planned: vec!["zone:search zut: the tests in crates/search/src/a_tests.rs (reached from the change)".into()],
        ..Report::default()
    };
    let text = report.text();
    assert!(!text.contains("0 tests"), "{text}");
    assert!(text.ends_with("plan: nothing was listed, run or written; how many tests would run is the size line's to say. exit 0"), "{text}");
    let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
    assert!(json["inventory"].is_null(), "{json}");
}

#[test]
fn wide_reason_in_text_and_json() {
    let report = Report { wide: Some("full set, Ting not installed".into()), ..Report::default() };
    assert_eq!(report.text(), "0 tests: 0 answered, 0 ran, 0 remaining. full set, Ting not installed. exit 0");
    let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
    assert_eq!(json["wide"], "full set, Ting not installed");
}
