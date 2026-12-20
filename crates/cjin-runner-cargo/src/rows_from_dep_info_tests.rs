// codechi:test zit
use super::rows_from_dep_info;
use cjin_rows::{ReadRows, Row, RowSource, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source<'a>(&'a Path);

impl RowSource for Source<'_> {
    fn top(&self) -> &Path { self.0 }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn forget(&self) { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { unreachable!() }
}

#[test]
fn dep_paths_belong_to_the_calling_repository() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for name in ["caller", "other"] {
        let admin = root.join("common/worktrees").join(name);
        fs::create_dir_all(&admin).unwrap();
        fs::write(admin.join("commondir"), "../..\n").unwrap();
        fs::create_dir(root.join(name)).unwrap();
        fs::write(root.join(name).join(".git"), format!("gitdir: {}\n", admin.display())).unwrap();
    }
    fs::create_dir_all(root.join("unrelated/.git")).unwrap();
    let top = root.join("caller");
    let info = root.join("unit.d");
    for (dep, expected) in [
        ("other/one/src/lib.rs", vec![Row::new(WT, "one/src/lib.rs", "fixed")]),
        ("unrelated/one/src/lib.rs", vec![]),
        ("caller/two/src/lib.rs", vec![Row::new(WT, "two/src/lib.rs", "fixed")]),
    ] {
        let path = root.join(dep);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "").unwrap();
        fs::write(&info, format!("unit: {}\n", path.to_string_lossy().replace(' ', "\\ "))).unwrap();
        let rows = rows_from_dep_info(&info, &top, &root.join("target"), &Source(&top), &BTreeSet::new());
        assert_eq!(rows.unwrap(), Some(expected), "{dep}");
    }
}
