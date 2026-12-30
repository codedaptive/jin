use super::held_carried;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Answer, Ran, Report};
use cjin_store::{HeldTest, Receipt};

#[test]
fn carried_tests_are_counted_once_and_the_receipt_reports_its_full_count() {
    let rid = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let mut failures = Vec::new();
    for (name, old_present, new_tests, complete, answered, ran, held, receipt, finding) in [
        ("all carried", true, true, false, false, false, 2,
            Some("zone:a zut: receipt 0123456789ab holds (the tests it holds, 2 tests)."),
            "zone:a zut holds; receipt 0123456789ab written (2 tests)."),
        ("one answered pass", true, true, false, true, false, 1,
            Some("zone:a zut: receipt 0123456789ab holds (the tests it holds, 2 tests)."),
            "zone:a zut holds; receipt 0123456789ab written (2 tests)."),
        ("one ran and failed", true, true, false, false, true, 1,
            Some("zone:a zut: receipt 0123456789ab holds (the tests it holds, 2 tests)."),
            "zone:a zut holds; receipt 0123456789ab written (2 tests)."),
        ("complete receipt", true, true, true, false, false, 2,
            Some("zone:a zut: receipt 0123456789ab holds (every test, 2 tests)."),
            "zone:a zut holds; receipt 0123456789ab written (2 tests)."),
        ("nothing carried", false, true, false, false, false, 0, None,
            "zone:a zut holds; receipt 0123456789ab written (2 tests)."),
        ("empty new receipt", true, false, false, false, false, 0, None,
            "zone:a zut holds with no test: none ran here and none holds a result; receipt 0123456789ab written."),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let make_receipt = |tests: &[&str]| Receipt::new(
                "zone:a".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
                tests.iter().map(|test| HeldTest {
                    test: (*test).into(), result: format!("result-{test}"), outcome: "pass".into(),
                }).collect(), vec![],
            ).unwrap();
            let old = old_present.then(|| make_receipt(&["t1", "t2"]));
            let mut new = make_receipt(if new_tests { &["t1", "t2"] } else { &[] });
            new.complete = complete;
            let case = || TestCase {
                id: "t2".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t2".into() },
            };
            let mut report = Report::default();
            if answered {
                report.answered.push((case(), Answer {
                    outcome: "pass".into(), result_id: "result-t2".into(), message: String::new(), reason: None,
                }));
            }
            if ran {
                report.ran.push(Ran {
                    case: case(), outcome: "fail".into(), why_error: String::new(), reason: None, seconds: Some(0.0),
                    result_id: "failed-t2".into(), output: String::new(), rows: vec![], reads: vec![],
                    compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
                    started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(),
                    evidence: Default::default(), tests_left: vec![], staged_run: None,
                });
            }
            held_carried::held_carried(&mut report, "zone:a", "zut", rid, old.as_ref(), Some(&new));
            assert_eq!(report.held, held, "{name}");
            assert_eq!(report.receipts, receipt.into_iter().collect::<Vec<_>>(), "{name}");
            assert_eq!(report.findings, [finding], "{name}");
        });
        match outcome {
            Ok(()) => eprintln!("{name}: passed"),
            Err(_) => {
                eprintln!("{name}: failed");
                failures.push(name);
            }
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
