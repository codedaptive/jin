// codechi:test zut
use crate::{Cargo, compilation::Compilation, key::key};
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource, WT};
use cjin_store::BuildReads;
use cjin_tracer::{Process, Traced};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use store_memory::Memory;

struct CompilerInput;

impl RowSource for CompilerInput {
    fn top(&self) -> &Path { Path::new("/nonexistent-listing") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) { unreachable!() }
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
    fn rows_from_reads(
        &self, reads: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, tracked: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        assert_eq!(reads, &BTreeSet::from([PathBuf::from("a/src/lib.rs")]));
        let untracked = (!tracked.contains("a/src/lib.rs")).then(|| "a/src/lib.rs".to_string());
        ReadRows {
            rows: vec![Row::new(WT, "a/src/lib.rs", "fixed")],
            untracked: untracked.into_iter().collect(), outputs: BTreeSet::new(),
        }
    }
}

#[test]
fn verify_uses_git_tracking_for_compiler_reads() {
    let meta = json!({"target_directory": "/nonexistent-listing/target"});
    let unit = Compilation {
        message: json!({"target": {"kind": ["lib"]}}), package: "a".into(),
        image: "/nonexistent-listing/target/a.rlib".into(), hash: "artifact".into(), fresh: false,
    };
    let rustc = Process {
        image: "rustc".into(), parent: 0,
        paths: [(unit.image.with_extension("d"), WT), ("a/src/lib.rs".into(), WT)].into(),
    };
    let trace = Traced { processes: [(1, rustc)].into(), ..Traced::default() };
    let with_read = BTreeSet::from(["a/src/lib.rs".into()]);
    let empty = BTreeSet::new();
    for (case, tracked, visible, expected) in [
        ("tracked but not visible", &with_read, &empty, Ok(BTreeSet::new())),
        ("visible but not tracked", &empty, &with_read,
            Err("a reads a/src/lib.rs, which git does not track. Track it, or declare it as outside in jin.toml.".to_string())),
    ] {
        let ctx = Execution {
            config: &JinConfig::default(), tracked, evaluator: &CompilerInput, state: Path::new("/nonexistent-listing/state"),
            tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
        };
        let store = Memory::default();
        let cargo = Cargo::new(ctx, visible).with_build_reads(&store);
        let actual = cargo.verify(std::slice::from_ref(&unit), &trace, SystemTime::UNIX_EPOCH, &meta);
        assert_eq!(actual.map_err(|error| match error {
            crate::BuildError::Listing(cjin_runner::ListingError::Fatal(message)) => message,
            other => panic!("{case}: {other:?}"),
        }), expected, "{case}");
        let identity = key(&unit.message, ctx.evaluator.top(), unit.image.parent().unwrap());
        assert_eq!(store.build_reads(&identity, &unit.hash).unwrap(),
            expected.ok().map(|_| vec![Row::new("wt", "a/src/lib.rs", "fixed")]), "{case}");
    }
}
