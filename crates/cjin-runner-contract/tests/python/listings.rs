// codechi:test rit
use super::*;
use cjin_rows::{LIST, STAT, WT};

#[test]
fn a_listing_the_tracer_could_not_start_for_is_kept_and_names_the_fault_once() {
    fixture("pytest", &[], |ctx| {
        let tracer = Fake::new([Traced {
            code: Some(0),
            output: "CJIN_NODE sample/test_a.py::test_one\nCJIN_COUNT 1\n".into(),
            unseen: vec!["python3 (TracerCannotStart: could not make the scratch TMPDIR: x)".into(), LOST.into()],
            ..Default::default()
        }]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        let listing = runner.list(&ctx.config.runners[0], "sample").unwrap();
        assert_eq!(listing.tests, [ID]);
        assert_eq!(runner.notes(), ["the tracer could not see python3 (TracerCannotStart: could not make the scratch TMPDIR: x), child (ReadLost) while listing sample."]);
    });
}

#[test]
fn pytest_listing_reports_no_temp_folder_instead_of_a_tracer_fault() {
    fixture("pytest", &[], |ctx| {
        let met = std::time::Instant::now();
        let tracer = Fake::new([Traced {
            no_temp_folder: Some(cjin_tracer::NoTempFolder {
                folder: "/tmp/x".into(), kind: std::io::ErrorKind::NotADirectory,
                message: "Not a directory (os error 20)".into(), met,
            }),
            unseen: vec!["python3 (TracerCannotStart: x)".into()],
            ..Default::default()
        }]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        let cause = "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory (os error 20)";
        assert_eq!(runner.list(&ctx.config.runners[0], "sample").err(), Some(cjin_runner::ListingError::Pending {
            message: cause.into(), tracer_fault: false, tests: vec![], stop: None, changed: None,
            fault: Some(cjin_runner::MetFault {
                fault: cjin_cases::ToolFault::new("no-temp-folder", "The same command once the temporary folder is one Jin can write"),
                cause: cause.into(), met,
            }),
        }));
        assert!(runner.notes().is_empty());
    });
}

fn with_listing(id: &str, check: impl FnOnce(&[Row], &dyn cjin_rows::RowSource)) {
    let tracked = ["sample/test_other.py", "value.py", "pytest.ini", "sample/test_a.py"];
    fixture("pytest", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        std::fs::write(top.join("value.py"), "N = 1").unwrap();
        std::fs::write(top.join("pytest.ini"), "[pytest]\n").unwrap();
        std::fs::write(
            top.join("sample/test_a.py"),
            r#"import os
from value import N
def test_one(): assert N
def test_names(): assert os.listdir("sample")
"#,
        )
        .unwrap();
        std::fs::write(top.join("sample/test_other.py"), "def test_other(): pass").unwrap();
        check(&passing(ctx, id).rows, ctx.evaluator);
    });
}

#[test]
fn framework_scans_do_not_register_a_directory_listing() {
    with_listing(ID, |rows, _| assert!(!rows.iter().any(|r| r.kind == LIST && r.name == "sample")));
}

#[test]
fn selecting_one_node_does_not_probe_a_sibling_test() {
    with_listing(ID, |rows, _| assert!(!rows.iter().any(|r| r.name == "sample/test_other.py")));
}

#[test]
fn earlier_shadow_candidates_are_registered_as_missing() {
    with_listing(ID, |inputs, _| {
        for path in ["sample/value.py", "sample/value.pyc", "value/__init__.py"] {
            assert!(inputs.contains(&Row::new(STAT, path, "-")), "{path}");
        }
        #[cfg(unix)]
        assert!(inputs.contains(&Row::new(STAT, "value.so", "-")));
    });
}

#[test]
fn the_resolved_module_is_registered_by_content() {
    with_listing(ID, |rows, evaluator| assert!(rows.contains(&evaluator.now(WT, "value.py"))));
}

#[test]
fn the_finder_stops_at_the_resolved_module() {
    with_listing(ID, |rows, _| assert!(!rows.iter().any(|r| r.name == "value.pyc")));
}

#[test]
fn a_directory_listing_requested_by_the_test_is_registered() {
    with_listing("r:sample/test_a.py::test_names", |rows, _| {
        assert!(rows.iter().any(|r| r.kind == LIST && r.name == "sample"));
    });
}
