// codechi:test rit
use super::*;
use cjin_rows::{LIST, STAT, WT};

#[test]
fn a_listing_the_tracer_could_not_start_for_runs_untraced_and_is_not_kept() {
    fixture("pytest", &[], |ctx| {
        let tracer = Fake::new([Traced {
            code: Some(2),
            output: concat!(
                "CJIN_NODE sample/test_a.py::test_one\n",
                "CJIN_UNCOLLECTED {\"path\":\"sample/test_broken.py\",\"output\":\"ImportError: missing module\"}\n",
                "CJIN_COUNT 1\n",
            ).into(),
            unseen: vec!["python3 (TracerCannotStart: could not make the scratch TMPDIR: x)".into(), LOST.into()],
            ..Default::default()
        }]);
        let runner = Pytest::new(Execution { tracer: &tracer, ..ctx });
        let listing = runner.list(&ctx.config.runners[0], "sample");
        assert!(matches!(&listing, Err(cjin_runner::ListingError::Pending { tracer_fault: true, .. })));
        if let Err(cjin_runner::ListingError::Pending { tests, message, .. }) = listing {
            assert_eq!(tests, [ID]);
            assert!(message.contains("python3"), "{message}");
            assert!(message.contains("could not make the scratch TMPDIR: x"), "{message}");
            assert_eq!(message.matches("sample/test_broken.py").count(), 1, "{message}");
            assert!(message.ends_with("sample/test_broken.py could not be collected: ImportError: missing module"), "{message}");
        }
        let notes = runner.notes();
        assert_fault_note(&notes, "sample", LOST);
        assert!(!notes.iter().any(|note| note.contains("TracerCannotStart")), "{notes:?}");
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
