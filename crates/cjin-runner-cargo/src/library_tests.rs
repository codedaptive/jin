// codechi:test zut
use super::{library_rows, separate_profiles};
use crate::CargoBuild;
use cjin_rows::{ReadRows, Row, RowSource};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-req171") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

#[test]
fn unreadable_dep_info_is_unknown_not_a_build_end() {
    let dir = tempfile::tempdir().unwrap();
    let info = dir.path().join("foo-abc.d");
    std::fs::create_dir(&info).unwrap();
    let message = serde_json::json!({
        "reason": "compiler-artifact", "profile": {"test": false}, "target": {"name": "foo"},
        "filenames": [dir.path().join("libfoo-abc.rlib")],
    });
    let mut build = CargoBuild { workspace: dir.path().into(), target_dir: dir.path().into(), ..CargoBuild::default() };
    assert_eq!(library_rows(&message, &mut build, &Source, &BTreeSet::new()), Ok(()));
    let reason = build.unknown.expect("no unknown reason");
    assert!(reason.contains(&info.display().to_string()), "{reason}");
    assert!(!reason.contains("is gone"), "{reason}");
}

#[test]
fn separate_profiles_marks_unreadable_harness_dep_info_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("foo-abc");
    let info = binary.with_extension("d");
    std::fs::create_dir(&info).unwrap();
    let mut build = CargoBuild {
        binaries: BTreeMap::from([("unit/foo".into(), binary)]),
        workspace: dir.path().into(),
        target_dir: dir.path().into(),
        library_target: Some("foo".into()),
        ..CargoBuild::default()
    };
    assert_eq!(separate_profiles(&mut build, &Source, &BTreeSet::new()), Ok(()));
    let reason = build.unknown.expect("no unknown reason");
    assert!(reason.contains(&info.display().to_string()), "{reason}");
    assert!(!reason.contains("is gone"), "{reason}");
}

#[test]
fn separate_profiles_marks_missing_harness_dep_info_unknown() {
    for (case, prior) in [("no prior reason", None), ("prior reason", Some("earlier reason"))] {
        let mut build = CargoBuild {
            binaries: BTreeMap::from([("unit/foo".into(), "/nonexistent-req171/target/debug/deps/foo-abc".into())]),
            workspace: "/nonexistent-req171".into(),
            target_dir: "/nonexistent-req171/target".into(),
            library_target: Some("foo".into()),
            unknown: prior.map(str::to_owned),
            ..CargoBuild::default()
        };
        assert_eq!(separate_profiles(&mut build, &Source, &BTreeSet::new()), Ok(()), "{case}");
        let reason = build.unknown.as_deref().unwrap_or_else(|| panic!("{case}: no unknown reason"));
        if let Some(expected) = prior {
            assert_eq!(reason, expected, "{case}");
        } else {
            assert!(reason.contains("/nonexistent-req171/target/debug/deps/foo-abc.d"), "{case}: {reason}");
            assert!(reason.contains("is gone"), "{case}: {reason}");
        }
    }
}
