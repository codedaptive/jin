// codechi:test zut
use crate::Cargo;
use crate::kept_places::{MODULE, PLACE};
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source(Vec<&'static str>);

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-listing-holds") }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn current(&self, row: &Row) -> String {
        if self.0.contains(&row.name.as_str()) { "changed".into() } else { row.hash.clone() }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn listing_holds() {
    let lock = Row::new(WT, "Cargo.lock", "old");
    let source = Row::new(WT, "src/a.rs", "h");
    let cases = [
        ("changed tracked lock", vec![lock.clone()], vec!["Cargo.lock"],
            BTreeSet::from(["Cargo.lock".into()]), true),
        ("changed untracked lock", vec![lock], vec!["Cargo.lock"], BTreeSet::new(), false),
        ("unchanged source", vec![source.clone()], vec![], BTreeSet::new(), true),
        ("changed source without a body row", vec![source], vec!["src/a.rs"],
            BTreeSet::new(), false),
        ("place and module rows are passed over",
            vec![Row::new(PLACE, "r:a/test/x::t", "src/a.rs"), Row::new(MODULE, "src/m.rs", "")],
            vec!["r:a/test/x::t", "src/m.rs"], BTreeSet::new(), true),
    ];
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let mut failures = Vec::new();
    for (case, rows, changed, tracked, expected) in cases {
        let evaluator = Source(changed);
        let runner = Cargo::new(Execution {
            config: &config, tracked: &tracked, evaluator: &evaluator,
            state: Path::new("/nonexistent-listing-holds/state"),
            tracer: &tracer, tools: None, events: None,
            permit: &permit,
        });
        let actual = runner.listing_holds(&rows);
        if actual != expected {
            failures.push(format!("{case}: got {actual}, expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
