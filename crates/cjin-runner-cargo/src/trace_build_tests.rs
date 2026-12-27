// codechi:test zut
use crate::Cargo;
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_tracer::Traced;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Repo;

impl RowSource for Repo {
    fn top(&self) -> &Path { Path::new("/repo") }
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { unreachable!() }
}

#[test]
fn trace_build_names_the_tracer_fault_whatever_the_build_returns() {
    let mut failures = Vec::new();
    for (label, code, over_limit, told, refused, success) in [
        ("over_limit", None, true, false, false, false),
        ("told", None, false, true, false, false),
        ("refused", None, false, false, true, false),
        ("failed build", Some(101), false, false, false, false),
        ("success", Some(0), false, false, false, true),
    ] {
        let tracer = tracer_fake::Fake::new([Traced {
            code, over_limit, told, refused,
            output: "build output\n".into(),
            unseen: vec!["child (ReadLost)".into(), "cargo (TracerCannotStart: could not make the scratch TMPDIR: x)".into()],
            ..Default::default()
        }]);
        let ctx = Execution {
            config: &JinConfig::default(), tracked: &BTreeSet::new(), evaluator: &Repo,
            state: Path::new("/repo/state"), tracer: &tracer, tools: None, events: None,
        };
        let runner = Cargo::new(ctx);
        *runner.host.lock().unwrap() = Some("aarch64-apple-darwin".into());
        let result = runner.trace_build(Path::new("/repo"), &[], "build-timeout", |_, _| None);
        if result.is_ok() != success {
            failures.push(format!("{label}: expected success={success}, got success={}", result.is_ok()));
        }
        let notes = runner.notes();
        if notes != ["the tracer could not see child (ReadLost), cargo (TracerCannotStart: could not make the scratch TMPDIR: x) while building /repo."] {
            failures.push(format!("{label}: notes {notes:?}"));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
