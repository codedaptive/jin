// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_rows::Row;
use cjin_store::*;
use cjin_store_db::open_store;
use store_memory::Memory;

#[allow(dead_code)]
pub(super) fn read(observed: &Observed) -> &[Observation] {
    match observed {
        Observed::Read(rows) => rows,
        Observed::Missing(reason) => panic!("missing observations: {reason}"),
    }
}
#[allow(dead_code)]
pub(super) fn both(check: impl Fn(&dyn Store)) {
    check(&Memory::default());
    let dir = tempfile::tempdir().unwrap();
    check(&open_store(dir.path(), "proof", OpenMode::Write).unwrap());
}
#[allow(dead_code)]
pub(super) fn both_built(build: Option<&str>, check: impl Fn(&dyn Store)) {
    check(&Memory::default().with_build(build.map(str::to_string)));
    let dir = tempfile::tempdir().unwrap();
    check(&open_store(dir.path(), "proof", OpenMode::Write).unwrap().with_build(build.map(str::to_string)));
}
#[allow(dead_code)]
pub(super) fn prune() -> Prune {
    Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }
}
pub(super) fn run<'a>(key: &'a str, outcome: &'a str, rows: &'a [Row]) -> SavedRun<'a> {
    SavedRun { test: "a", key, rows, duration_ms: 42, platform: "p", outcome, output: "log", caller: "test", group: None }
}
