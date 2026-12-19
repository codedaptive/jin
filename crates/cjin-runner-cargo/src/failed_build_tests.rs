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

struct Source {
    changed: Option<String>,
}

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
    fn changed_since(&self, _: &[Row], started: SystemTime) -> Option<String> {
        self.changed.clone().filter(|_| started == SystemTime::UNIX_EPOCH)
    }
}

#[test]
fn failed_build_reads() {
    let rows = vec![Row::new("wt", "a/Cargo.toml", "fixed"), Row::new("wt", "a/src/lib.rs", "fixed")];
    let both = BTreeSet::from(["a/Cargo.toml".to_string(), "a/src/lib.rs".to_string()]);
    let manifest = BTreeSet::from(["a/Cargo.toml".to_string()]);
    let untracked = "a/src/lib.rs, which git does not track";
    let started = SystemTime::UNIX_EPOCH;
    for (case, tracked, visible, changed, fatal) in [
        ("a failed build gives its reads", &both, None, None, None),
        ("an untracked read stops recording", &manifest, None, None, Some(untracked)),
        ("an edited read stops recording", &both, None, Some("a/src/lib.rs"), Some("a/src/lib.rs changed during the Cargo build")),
        ("Cargo keeps tracked reads outside visible", &both, Some(&manifest), None, None),
        ("Cargo rejects visible but untracked reads", &manifest, Some(&both), None, Some(untracked)),
        ("Cargo checks reads from the build's start", &both, Some(&both), Some("a/src/lib.rs"), Some("a/src/lib.rs changed during the Cargo build")),
    ] {
        let source = Source { changed: changed.map(String::from) };
        let traced = Traced {
            code: Some(101),
            reads: ["a/src/lib.rs".into(), "a/Cargo.toml".into()].into(),
            output: "error: missing type".into(), ..Traced::default()
        };
        let error = if let Some(visible) = visible {
            let tracer = tracer_fake::Fake::new([traced]);
            let config = JinConfig::default();
            let ctx = Execution {
                config: &config, tracked, evaluator: &source, state: Path::new("/nonexistent-listing/state"),
                tracer: &tracer, tools: None, events: None,
            };
            Cargo::new(ctx, visible).trace_build(Path::new("/nonexistent-listing/a"), &[], started, "listing-timeout").err().expect(case)
        } else {
            failed_build(&source, tracked, &traced, started)
        };
        let message = match (error, fatal) {
            (ListingError::Failed { message, reads }, None) => {
                assert_eq!(reads, rows, "{case}");
                message
            }
            (ListingError::Fatal(message), Some(reason)) => {
                assert_eq!(message.matches(reason).count(), 1, "{case}: {message}");
                assert_eq!(message.matches("a/src/lib.rs").count(), 1, "{case}: {message}");
                message
            }
            (error, _) => panic!("{case}: {error:?}"),
        };
        assert!(message.starts_with("Cargo build failed") && message.contains("error: missing type"), "{case}: {message}");
    }
}
