// codechi:test zit
use cjin_launch::Launch;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use cjin_runner::{Ending, RunError, TestRun};
use std::sync::Mutex;
use store_memory::Memory;

#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

#[test]
fn launch_reports_every_unkept_test_and_keeps_the_first_batch_line() {
    for (label, nodes, changed, fault, retry_on_change, expected_calls, expected, changed_findings) in [
        (
            "one batch",
            vec![("a", "x.py::a"), ("b", "x.py::b"), ("c", "x.py::c")],
            true, None, None,
            vec!["a,b,c"],
            Some("x.py changed while a ran; tests left: a, b, c (3)."),
            vec!["x.py changed while a ran; tests left: a, b, c (3)."],
        ),
        (
            "first of two batches",
            vec![("a", "x.py::a"), ("b", "x.py::b"), ("c", "y.py::c")],
            true, None, None,
            vec!["a,b", "c"],
            Some("x.py changed while a ran; tests left: a, b (2)."),
            vec!["x.py changed while a ran; tests left: a, b (2).", "y.py changed while c ran; tests left: c (1)."],
        ),
        (
            "kept batch",
            vec![("a", "x.py::a"), ("b", "x.py::b"), ("c", "x.py::c")],
            false, None, None,
            vec!["a,b,c"],
            None,
            vec![],
        ),
        (
            "changed with fault",
            vec![("a", "x.py::a"), ("b", "x.py::b")],
            true, Some("fault"), None,
            vec!["a,b"],
            Some("x.py changed while a ran; tests left: a, b (2)."),
            vec!["x.py changed while a ran; tests left: a, b (2)."],
        ),
        (
            "changed with retry inputs",
            vec![("a", "x.py::a"), ("b", "x.py::b")],
            true, None, Some(vec![]),
            vec!["a,b"],
            Some("x.py changed while a ran; tests left: a, b (2)."),
            vec!["x.py changed while a ran; tests left: a, b (2)."],
        ),
        (
            "unchanged with fault",
            vec![("a", "x.py::a")],
            false, Some("fault"), None,
            vec!["a"],
            None,
            vec![],
        ),
    ] {
        let cases: Vec<_> = nodes.into_iter().map(|(id, node)| (
            TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: node.into() } },
            vec!["new test".into()],
        )).collect();
        let calls = Mutex::new(Vec::new());
        let mut report = Report::default();
        Launch { files: files_of(&cases), ..Launch::default() }.run(
            &Memory::default(), "host", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            |_| (".".to_string(), None),
            |unit| {
                calls.lock().unwrap().push(unit.iter().map(|case| case.id.as_str()).collect::<Vec<_>>().join(","));
                if changed || fault.is_some() {
                    Err(RunError::from(Ending::Pending {
                        message: "file changed".into(), fault: fault.map(str::to_string), tracer_fault: false,
                        changed: changed.then(|| unit[0].file()), retry_on_change: retry_on_change.clone(), reads: Vec::new(),
                    }))
                } else {
                    Ok(unit.iter().map(|_| TestRun {
                        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(),
                        output: String::new(), duration_ms: 1, leftovers: vec![], rows: vec![],
                        group: None, fault: None, untracked: Vec::new(),
                    }).collect())
                }
            },
        ).unwrap();
        assert_eq!(*calls.lock().unwrap(), expected_calls, "{label}");
        assert_eq!(report.unkept_line.as_deref(), expected, "{label}");
        assert_eq!(report.findings.iter().filter(|f| f.contains(" changed while ")).map(String::as_str).collect::<Vec<_>>(), changed_findings, "{label}");
    }
}
