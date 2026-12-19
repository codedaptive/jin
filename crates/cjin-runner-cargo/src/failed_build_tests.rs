// codechi:test zut
use super::{failed_build::failed_build, Cargo};
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_runner::ListingError;
use cjin_tracer::Traced;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-listing") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, reads: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, tracked: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        let rows: Vec<_> = reads.iter().map(|path| self.now("wt", path.to_str().unwrap())).collect();
        let untracked = rows.iter().filter(|row| !tracked.contains(&row.name)).map(|row| row.name.clone()).collect();
        ReadRows { rows, untracked, outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

#[test]
fn failed_build_reads() {
    let rows = vec![Row::new("wt", "a/Cargo.toml", "fixed"), Row::new("wt", "a/src/lib.rs", "fixed")];
    let tracked = BTreeSet::from(["a/Cargo.toml".to_string(), "a/src/lib.rs".to_string()]);
    for (case, visible, through_cargo, over_limit, expected) in [
        ("a failed build gives its reads", tracked.clone(), false, false, rows.clone()),
        ("an untracked read keeps none", BTreeSet::from(["a/Cargo.toml".into()]), false, false, vec![]),
        ("a build stopped at its deadline keeps none", tracked.clone(), false, true, vec![]),
        ("a failed Cargo listing comes back with its reads", tracked, true, false, rows),
    ] {
        let traced = Traced {
            code: if over_limit { None } else { Some(101) }, over_limit,
            reads: ["a/src/lib.rs".into(), "a/Cargo.toml".into()].into(),
            output: "error: missing type".into(), ..Traced::default()
        };
        let error = if through_cargo {
            let tracer = tracer_fake::Fake::new([traced]);
            let config = JinConfig::default();
            let ctx = Execution {
                config: &config, tracked: &visible, evaluator: &Source, state: Path::new("/nonexistent-listing/state"),
                tracer: &tracer, tools: None, events: None,
            };
            Cargo::new(ctx, &visible).trace_build(Path::new("/nonexistent-listing/a"), &[], "listing-timeout").err().expect(case)
        } else {
            failed_build(&Source, &visible, &traced)
        };
        let ListingError::Failed { message, reads } = error else { panic!("{case}: {error:?}") };
        assert_eq!(reads, expected, "{case}");
        assert!(message.starts_with("Cargo build failed") && message.contains("error: missing type"), "{case}: {message}");
    }
}
