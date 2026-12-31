// codechi:test zut
use super::compiled_inputs;
use cjin_rows::{ReadRows, Row, RowSource};
use serde_json::json;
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
fn unreadable_dep_info_leaves_library_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let artifact = dir.path().join("libx.rlib");
    std::fs::create_dir(artifact.with_extension("d")).unwrap();
    let message = json!({
        "reason": "compiler-artifact", "package_id": "x", "profile": {"test": false},
        "target": {"kind": ["lib"]}, "filenames": [artifact]
    }).to_string();
    let result = compiled_inputs(&message, dir.path(), dir.path(), &json!({"packages": []}), &Source, &BTreeSet::new());
    assert!(result.is_ok(), "{result:?}");
    let mut inputs = result.unwrap();
    assert_eq!(inputs.remove("x").unwrap().library, None);
}

#[test]
fn missing_dep_info_leaves_linked_inputs_unknown() {
    let library = |test: bool| json!({
        "reason": "compiler-artifact", "package_id": "foo", "profile": {"test": test}, "target": {"kind": ["lib"]},
        "filenames": ["/nonexistent-req171/target/debug/deps/libfoo-abc.rlib", "/nonexistent-req171/target/debug/deps/libfoo-abc.rmeta"]
    }).to_string();
    let script = json!({
        "reason": "compiler-artifact", "package_id": "foo", "profile": {"test": false}, "target": {"kind": ["custom-build"]},
        "filenames": ["/nonexistent-req171/target/debug/build/foo-abc/build-script-build"]
    }).to_string();
    let meta = json!({"packages": []});
    for (case, messages, expected) in [
        ("library", vec![library(false)], Some((None, Some(vec![])))),
        ("script", vec![script.clone()], Some((Some(vec![]), None))),
        ("library then script", vec![library(false), script], Some((None, None))),
        ("test profile", vec![library(true)], None),
    ] {
        let mut inputs = compiled_inputs(&messages.join("\n"), Source.top(), &Source.top().join("target"), &meta, &Source, &BTreeSet::new())
            .unwrap_or_else(|e| panic!("{case}: {e}"));
        assert_eq!(inputs.remove("foo").map(|c| (c.library, c.script)), expected, "{case}");
        assert!(inputs.is_empty(), "{case}: unexpected entries {inputs:?}");
    }
}
