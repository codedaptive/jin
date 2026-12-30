// codechi:test zut
use crate::ending_kept::ending_kept;
use cjin_cases::{TestCase, TestKind, ToolFault, STORE_NOT_READY};
use cjin_report::{Ran, Report};

#[test]
fn ending_kept_tracks_finished_work_not_the_stop_mark() {
    for (row, run, extra, mark, store_failed, refused, fault, expected) in [
        ("nothing", None, "", None, false, false, false, None),
        ("mark alone", None, "", Some(true), false, false, false, None),
        ("store failed before work", None, "", None, true, false, false, None),
        ("store not ready before work", None, "", None, false, false, true, None),
        ("refused before work", None, "", Some(true), false, true, false, None),
        ("skipped is not finished", Some(("skipped", "result")), "", Some(true), false, false, false, None),
        ("held receipt is not new", None, "held", Some(true), false, false, false, None),
        ("untracked read alone is never stored", Some(("pass", "")), "", Some(true), false, false, false, None),
        ("untracked read and saved result", Some(("pass", "")), "saved result", Some(true), false, false, false, Some(true)),
        ("saved result", Some(("pass", "result")), "", Some(true), false, false, false, Some(true)),
        ("saved receipt", None, "written", Some(true), false, false, false, Some(true)),
        ("unsaved receipt", None, "unwritten", None, false, false, false, Some(false)),
        ("unsaved receipt overrides saved result", Some(("pass", "result")), "unwritten", Some(true), false, false, false, Some(false)),
        ("receipt prose is not evidence", None, "misleading written", Some(true), false, false, false, None),
        ("empty receipt prose is not evidence", None, "misleading empty", Some(true), false, false, false, None),
        ("result after failed store", Some(("pass", "")), "", None, true, false, false, Some(false)),
        ("receipt after failed store", None, "written", None, true, false, false, Some(false)),
        ("receipt due after store not ready", None, "unwritten", None, false, false, true, Some(false)),
        ("not_run prose is not evidence", None, "misleading not_run", None, false, false, true, None),
        ("result after store not ready", Some(("fail", "")), "", None, false, false, true, Some(false)),
        ("failed save overrides mark", Some(("pass", "")), "", Some(true), true, false, false, Some(false)),
        ("refusal overrides mark", Some(("pass", "")), "", Some(true), false, true, false, Some(false)),
        ("core did not keep result", Some(("pass", "")), "", Some(false), false, false, false, Some(false)),
    ] {
        let result = |node: &str, outcome: &str, result_id: &str| Ran {
            case: TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() } },
            outcome: outcome.into(), reason: None, why_error: String::new(), seconds: Some(0.0),
            result_id: result_id.into(),
            output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
            started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(),
            evidence: Default::default(), tests_left: vec![], staged_run: None,
        };
        let ran = run.into_iter().map(|(outcome, id)| result("test_a", outcome, id)).collect();
        let faults = if fault { vec![ToolFault::new(STORE_NOT_READY, "retry")] } else { vec![] };
        let mut report = Report { ran, stop_kept: mark, faults, ..Report::default() };
        match extra {
            "saved result" => report.ran.push(result("test_b", "pass", "result")),
            "written" => report.receipt_written = Some(true),
            "unwritten" => report.receipt_written = Some(false),
            "misleading written" => report.findings.push("a zut holds; receipt 0123456789ab written (2 tests).".into()),
            "misleading empty" => report.findings.push("a zut holds with no test: none ran here and none holds a result; receipt 0123456789ab written.".into()),
            "held" => report.receipts.push("a zut: receipt 0123456789ab holds (every test, 2 tests).".into()),
            "misleading not_run" => report.not_run.push("a zit: not run; zut has no receipt in a: store not ready, results not kept: busy.".into()),
            _ => {}
        }
        assert_eq!(ending_kept(&report, store_failed, refused), expected, "{row}");
    }
}
