// codechi:test zut
use super::failed_build::failed_build;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_runner::ListingError;
use cjin_tracer::Traced;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub(super) struct Source {
    pub(super) changed: Option<String>,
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

pub(super) fn failure() -> Traced {
    Traced {
        code: Some(101),
        reads: ["a/src/lib.rs".into(), "a/Cargo.toml".into()].into(),
        output: "error: missing type".into(), ..Traced::default()
    }
}

pub(super) fn assert_failure(case: &str, error: ListingError, changed: Option<&str>, reason: Option<&str>) {
    let message = match (error, changed, reason) {
        (ListingError::Failed { message, reads }, None, None) => {
            assert_eq!(reads, vec![Row::new("wt", "a/Cargo.toml", "fixed"), Row::new("wt", "a/src/lib.rs", "fixed")], "{case}");
            message
        }
        (ListingError::Pending { message, tracer_fault: false, tests }, Some(file), Some(reason)) => {
            assert!(tests.is_empty(), "{case}");
            assert_eq!(message.matches(reason).count(), 1, "{case}: {message}");
            assert_eq!(message.matches(file).count(), 1, "{case}: {message}");
            message
        }
        (ListingError::Fatal(message), None, Some(reason)) => {
            assert_eq!(message.matches(reason).count(), 1, "{case}: {message}");
            assert_eq!(message.matches("a/src/lib.rs").count(), 1, "{case}: {message}");
            message
        }
        (error, ..) => panic!("{case}: {error:?}"),
    };
    assert!(message.starts_with("Cargo build failed") && message.contains("error: missing type"), "{case}: {message}");
}

#[test]
fn failed_build_reads() {
    let both = BTreeSet::from(["a/Cargo.toml".to_string(), "a/src/lib.rs".to_string()]);
    let manifest = BTreeSet::from(["a/Cargo.toml".to_string()]);
    for (case, tracked, changed, reason) in [
        ("a failed build gives its reads", &both, None, None),
        ("an untracked read stops recording", &manifest, None, Some("a/src/lib.rs, which git does not track")),
        ("an edited read stops recording", &both, Some("a/src/lib.rs"), Some("a/src/lib.rs changed during the Cargo build")),
    ] {
        let source = Source { changed: changed.map(String::from) };
        assert_failure(case, failed_build(&source, tracked, &failure(), SystemTime::UNIX_EPOCH).into(), changed, reason);
    }
}
