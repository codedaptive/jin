// codechi:test zut
use cjin_cases::{TestCase, TestKind};
use cjin_feedback::{feedback, tests_per_package, Looked};
use cjin_rows::{Row, WT};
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
    let looked = Looked { id: "t", rows: &rows, duration_ms: 5000, why: &[], pytest: false };
    assert!(feedback(&[looked], "ran", &Default::default(), &packages, true).is_empty());
    rows.push(Row::new(WT, "p/c/new.rs", "x"));
    let looked = Looked { id: "t", rows: &rows, duration_ms: 0, why: &[], pytest: false };
    let found = feedback(&[looked], "ran", &Default::default(), &packages, false);
    assert_eq!(found[0].kind, "broad");
    assert!(found[0].nature.contains("p/c"));
    assert!(found[0].recommendation.is_none());
}
#[test]
fn slow_and_wide_thresholds() {
    let rows = vec![Row::new(WT, "p", "x"); 201];
    let looked = Looked { id: "t", rows: &rows, duration_ms: 5001, why: &[], pytest: true };
    let found = feedback(&[looked], "ran", &Default::default(), &Default::default(), true);
    assert_eq!(found.iter().map(|f| f.kind.as_str()).collect::<Vec<_>>(), ["slow", "wide"]);
    assert!(found.iter().all(|f| f.recommendation.is_some()));
}

#[test]
fn more_than_fifty_cases_make_a_small_package_broad() {
    let rows = [Row::new(WT, "pkg/lib.rs", "a")];
    let roots = ["pkg".to_string()].into();
    for (count, expected) in [(50, 0), (51, 1)] {
        let case = Looked { id: "one", rows: &rows, duration_ms: 0, why: &[], pytest: false };
        let result = feedback(&[case], "would run", &[("pkg".into(), count)].into(), &roots, true);
        assert_eq!(result.len(), expected);
        if let Some(finding) = result.first() {
            assert_eq!(finding.kind, "broad");
            assert!(finding.recommendation.is_some());
        }
    }
}
