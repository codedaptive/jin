// codechi:test rit
use cjin_cases::JinConfig;
use cjin_procedure::{current_declared, Declared, Runners, World};
use cjin_repo::{FileStates, Files, Repository};
use cjin_rows::{ReadRows, Row, RowSource};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Unused;

impl Runners for Unused {
    fn runner(&self, _: &str) -> &dyn cjin_runner::Runner { unreachable!() }
}

impl RowSource for Unused {
    fn top(&self) -> &Path { unreachable!() }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { unreachable!() }
}

struct Blobs;

impl Repository for Blobs {
    fn files(&self, _: &Path) -> Result<Files, String> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, String> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, String> { unreachable!() }
    fn blobs(&self, _: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, String> {
        if ids == ["bad"] { return Err("read failed".into()); }
        assert_eq!(ids, ["abc"]);
        Ok(BTreeMap::from([("abc".into(), b"// codechi:test zit\n".to_vec())]))
    }
}

#[test]
fn current_declarations_prefer_disk_then_the_state_blob() {
    let top = std::env::temp_dir().join(format!("jin-current-declared-{}", std::process::id()));
    std::fs::create_dir(&top).unwrap();
    std::fs::write(top.join("disk.rs"), "// codechi:test zut\n").unwrap();
    let mut world = World {
        top: &top, config: &JinConfig { levels: vec!["zut".into(), "zit".into()], ..Default::default() },
        store: &store_memory::Memory::default(), ting: &ting_fake::Fake::default(), repo: &Blobs,
        runners: &Unused, rows: &Unused, platform: "test", ready: &|_| true, fits: &|_| true, say: &|_| {},
    };
    let states = BTreeMap::from([("disk.rs".into(), "bad".into()), ("sparse.rs".into(), "abc+x".into())]);
    let found = current_declared(&world, &states).unwrap();
    for (file, level) in [("disk.rs", "zut"), ("sparse.rs", "zit")] {
        assert_eq!(found[file], Declared::Listed(level.into()), "{file}");
    }
    let absent = BTreeMap::from([("missing.rs".into(), "bad".into())]);
    assert!(current_declared(&world, &absent).unwrap_err().starts_with("4:"));
    let empty = repo_fake::Fake(Files::default(), FileStates::default(), BTreeMap::new());
    world.repo = &empty;
    assert_eq!(current_declared(&world, &absent).unwrap()["missing.rs"], Declared::Undeclared);
    std::fs::remove_dir_all(top).unwrap();
}
