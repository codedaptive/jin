// codechi:test rit
use cjin_cases::{TestCase, TestKind};
use cjin_feedback::{feedback, tests_per_package, Looked};
use cjin_rows::{Row, OUT, WT};
macro_rules! unreadable_cases {
    ($($name:ident: ($inputs:expr, $expected:expr $(,)?)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let inputs: Vec<(&str, Vec<Row>)> = $inputs;
            let looked: Vec<_> = inputs.iter().map(|(id, rows)| Looked {
                id, package: None, rows, duration_ms: 0, why: &[], pytest: false,
            }).collect();
            let found = feedback(&looked, "ran", &Default::default(), &Default::default(), true);
            let unreadable: Vec<_> = found.iter().filter(|f| f.kind == "unreadable").collect();
            let expected: Vec<(&str, Vec<&str>)> = $expected;
            assert_eq!(unreadable.len(), expected.len());
            for (path, tests) in expected {
                let matching: Vec<_> = unreadable.iter().filter(|f| f.nature.contains(path)).collect();
                assert_eq!(matching.len(), 1, "{path}");
                assert_eq!(matching[0].kind, "unreadable");
                assert_eq!(matching[0].tests, tests, "{path}");
            }
        })+
    };
}

unreadable_cases! {
    unreadable_paths_name_each_dependent_test_once: (
        vec![
            ("z", vec![Row::new(WT, "data/x", "unreadable:12"), Row::new(OUT, "/opt/y", "unreadable:13"), Row::new(WT, "data/x", "unreadable:12")]),
            ("a", vec![Row::new(WT, "data/x", "unreadable:14")]),
        ],
        vec![("data/x", vec!["a", "z"]), ("/opt/y", vec!["z"])],
    ),
    readable_paths_produce_no_unreadable_feedback: (
        vec![("a", vec![Row::new(WT, "data/x", "blob-id"), Row::new(OUT, "/opt/y", "-")])],
        vec![],
    ),
}

#[test]
fn counts_only_cargo_cases() {
    let mut case = TestCase { id: "p:a".into(), runner: "p".into(), kind: TestKind::Pytest { node: "a".into() } };
    assert!(tests_per_package(&[case.clone()]).is_empty());
    case.kind = TestKind::Cargo { root: "root".into(), kind: "test".into(), target: "file".into(), name: "a".into() };
    assert_eq!(tests_per_package(&[case.clone(), case])["root"], 2);
}
#[test]
fn broad_uses_nearest_package_and_distinct_existing_sources() {
    let mut rows: Vec<_> = (0..20).map(|n| Row::new(WT, format!("p/c/{n}.rs"), "x")).collect();
    rows.extend([rows[0].clone(), Row::new(WT, "p/c/gone.rs", "-")]);
    let packages = ["p".into(), "p/c".into()].into();
    let looked = Looked { id: "t", package: Some("p/c"), rows: &rows, duration_ms: 5000, why: &[], pytest: false };
    assert!(feedback(&[looked], "ran", &Default::default(), &packages, true).is_empty());
    rows.push(Row::new(WT, "p/c/new.rs", "x"));
    let looked = Looked { id: "t", package: Some("p/c"), rows: &rows, duration_ms: 0, why: &[], pytest: false };
    let found = feedback(&[looked], "ran", &Default::default(), &packages, false);
    assert_eq!(found[0].kind, "broad");
    assert!(found[0].nature.contains("p/c"));
    assert!(found[0].recommendation.is_none());
}
#[test]
fn slow_and_wide_thresholds() {
    let rows = vec![Row::new(WT, "p", "x"); 201];
    let looked = Looked { id: "t", package: None, rows: &rows, duration_ms: 5001, why: &[], pytest: true };
    let found = feedback(&[looked], "ran", &Default::default(), &Default::default(), true);
    assert_eq!(found.iter().map(|f| f.kind.as_str()).collect::<Vec<_>>(), ["slow", "wide"]);
    assert!(found.iter().all(|f| f.recommendation.is_some()));
}

#[test]
fn more_than_fifty_cases_make_a_small_package_broad() {
    let rows = [Row::new(WT, "pkg/lib.rs", "a")];
    let roots = ["pkg".to_string()].into();
    for (count, expected) in [(50, 0), (51, 1)] {
        let case = Looked { id: "one", package: Some("pkg"), rows: &rows, duration_ms: 0, why: &[], pytest: false };
        let result = feedback(&[case], "would run", &[("pkg".into(), count)].into(), &roots, true);
        assert_eq!(result.len(), expected);
        if let Some(finding) = result.first() {
            assert_eq!(finding.kind, "broad");
            assert!(finding.recommendation.is_some());
        }
    }
}

/// Ruling 68: a test of package `search` that was built from or read 21 files of package `shared` makes no feedback
/// about `shared`, which no test of this run belongs to; the same files in its own package do.
#[test]
fn r68_broad_feedback_names_only_the_package_a_selected_test_belongs_to() {
    let rows: Vec<_> = (0..21).map(|n| Row::new(WT, format!("crates/shared/src/{n}.rs"), "x")).collect();
    let packages = ["crates/search".to_string(), "crates/shared".to_string()].into();
    let looked = Looked { id: "rs:crates/search/test/t::a", package: Some("crates/search"), rows: &rows, duration_ms: 0, why: &[], pytest: false };
    let found = feedback(&[looked], "ran", &Default::default(), &packages, true);
    assert!(found.is_empty(), "feedback named a package no selected test belongs to: {:?}", found.iter().map(|f| &f.nature).collect::<Vec<_>>());
    let own: Vec<_> = (0..21).map(|n| Row::new(WT, format!("crates/search/src/{n}.rs"), "x")).collect();
    let looked = Looked { id: "rs:crates/search/test/t::a", package: Some("crates/search"), rows: &own, duration_ms: 0, why: &[], pytest: false };
    let found = feedback(&[looked], "ran", &Default::default(), &packages, true);
    assert!(found[0].nature.contains("crates/search"), "{}", found[0].nature);
}

/// Trial 2, item 7: broad-crate feedback says what selected the tests now, never a count of edited files it does not
/// know: tests selected by Ting's reach from one edit are not "this change edited 1 files".
#[test]
fn broad_feedback_says_why_the_tests_were_selected() {
    let rows: Vec<_> = (0..30).map(|n| Row::new(WT, format!("crates/search/src/{n}.rs"), "x")).collect();
    let packages = ["crates/search".to_string()].into();
    let why = ["reached from the change".to_string()];
    let looked: Vec<Looked> = (0..3).map(|_| Looked { id: "rs:crates/search/unit/search::a", package: Some("crates/search"), rows: &rows,
        duration_ms: 0, why: &why, pytest: false }).collect();
    let found = feedback(&looked, "ran", &Default::default(), &packages, false);
    let nature = &found[0].nature;
    assert!(!nature.contains("edited"), "{nature}");
    assert!(nature.contains("reached from the change") && nature.contains("built from its 30 files"), "{nature}");
}
