// codechi:test zut
use crate::Cargo;
use cjin_cases::{FileRole, FileRoles, JinConfig, RunnerConfig};
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-kept-roles") }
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
fn kept_roles_classify_placed_tests_and_modules() {
    use FileRole::{ProductWithTests, TestFile};
    let inline = "r:a/unit/a::both::t";
    let target = "r:a/test/it::from_path";
    let rows = [
        ("named module", vec!["r:a/unit/a::x_tests::t"], vec![("r:a/unit/a::x_tests::t", "a/src/x_tests.rs")], vec![], vec![("a/src/x_tests.rs", TestFile)]),
        ("test target", vec!["r:a/test/it::t"], vec![("r:a/test/it::t", "a/tests/it.rs")], vec![], vec![("a/tests/it.rs", TestFile)]),
        ("compiled module", vec!["r:a/unit/a::checks::t"], vec![("r:a/unit/a::checks::t", "a/src/checks.rs")], vec!["a/src/checks.rs"], vec![("a/src/checks.rs", TestFile)]),
        ("inline product", vec!["r:a/unit/a::m::tests::t"], vec![("r:a/unit/a::m::tests::t", "a/src/m.rs")], vec![], vec![("a/src/m.rs", ProductWithTests)]),
        ("inline then target", vec![inline, target], vec![(inline, "a/src/both.rs"), (target, "a/src/both.rs")], vec![], vec![("a/src/both.rs", TestFile)]),
        ("target then inline", vec![target, inline], vec![(inline, "a/src/both.rs"), (target, "a/src/both.rs")], vec![], vec![("a/src/both.rs", TestFile)]),
        ("doc only product", vec!["r:a/doc/lib::src/lib.rs - x (line 1)"], vec![], vec![], vec![("a/src/lib.rs", ProductWithTests)]),
        ("doc in test module file", vec!["r:a/doc/lib::src/x_tests.rs - y (line 2)", "r:a/unit/a::x_tests::t"], vec![("r:a/unit/a::x_tests::t", "a/src/x_tests.rs")], vec![], vec![("a/src/x_tests.rs", TestFile)]),
        ("test module then doc", vec!["r:a/unit/a::x_tests::t", "r:a/doc/lib::src/x_tests.rs - y (line 2)"], vec![("r:a/unit/a::x_tests::t", "a/src/x_tests.rs")], vec![], vec![("a/src/x_tests.rs", TestFile)]),
        ("doc in untracked file", vec!["r:a/doc/lib::src/gone.rs - z (line 3)"], vec![], vec![], vec![]),
        ("folder excluded", vec!["r:a/unit/a::folder::t"], vec![("r:a/unit/a::folder::t", "a/src/")], vec![], vec![]),
        ("no placement", vec!["r:a/unit/a::missing::t"], vec![], vec![], vec![]),
        ("outside module excluded", vec![], vec![], vec!["b/src/c.rs"], vec![]),
        ("module without placed test", vec![], vec![], vec!["a/src/only_mod.rs"], vec![]),
    ];
    assert_roles(rows);
}

#[test]
fn kept_roles_target_folders() {
    use FileRole::TestFile;
    assert_roles([
        ("test target folder", vec!["r:a/test/it::t"], vec![("r:a/test/it::t", "a/tests/it/")], vec![], vec![("a/tests/it/", TestFile)]),
        ("bench target folder", vec!["r:a/bench/speed::t"], vec![("r:a/bench/speed::t", "a/benches/speed/")], vec![], vec![("a/benches/speed/", TestFile)]),
        ("bin target folder", vec!["r:a/bin/app::t"], vec![("r:a/bin/app::t", "a/src/bin/app/")], vec![], vec![]),
        ("library unit folder", vec!["r:a/unit/a::t"], vec![("r:a/unit/a::t", "a/src/")], vec![], vec![]),
    ]);
}

type RoleRow<'a> = (&'a str, Vec<&'a str>, Vec<(&'a str, &'a str)>, Vec<&'a str>, Vec<(&'a str, FileRole)>);

fn assert_roles<const N: usize>(rows: [RoleRow<'_>; N]) {
    let config = JinConfig::default();
    let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec![], program: None };
    let tracer = tracer_fake::Fake::new([]);
    let tracked = BTreeSet::from(["a/src/lib.rs".into(), "a/src/x_tests.rs".into()]);
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source, state: Path::new("/nonexistent-kept-roles/state"),
        tracer: &tracer, tools: None, events: None, permit: &permit };
    let mut failed = Vec::new();
    for (label, tests, placed, modules, expected) in rows {
        let cargo = Cargo::new(ctx);
        cargo.placed.lock().unwrap().extend(placed.into_iter().map(|(id, file)| (id.into(), file.into())));
        cargo.modules.lock().unwrap().extend(modules.into_iter().map(String::from));
        let tests = tests.into_iter().map(String::from).collect::<Vec<_>>();
        let expected = FileRoles(expected.into_iter().map(|(file, role)| (file.into(), role)).collect());
        let actual = cargo.kept_roles(&runner, &tests);
        if actual != expected { failed.push(format!("{label}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
