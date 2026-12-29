// codechi:test zit
use super::own_kept;
use cjin_cases::{JinConfig, RunnerConfig, ZoneConfig};
use cjin_nodes::Tree;
use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

struct Repo;

impl Repository for Repo {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
    fn files(&self, _: &Path) -> Result<Files, RunFault> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }
    fn blobs(&self, _: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, RunFault> {
        Ok([
            ("a0", "// codechi:test zut\nfn x() {}\n"),
            ("a1", "// codechi:test   zut\nfn x() {}\n"),
            ("a2", "// codechi:test zut\nfn y() {}\n"),
            ("a3", "fn x() {}\n"),
        ].into_iter().filter(|(id, _)| ids.iter().any(|asked| asked == id))
            .map(|(id, text)| (id.to_owned(), text.as_bytes().to_vec())).collect())
    }
}

#[test]
fn relevel_drops_only_newly_gained_placements() {
    let top = Path::new("/nonexistent/jin-own-kept");
    let file = "a/x.rs";
    let config = JinConfig {
        levels: vec!["zut".into(), "zit".into(), "rit".into()],
        zones: vec![ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false }],
        runners: vec![RunnerConfig { name: "cargo".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..JinConfig::default()
    };
    let tree = Tree::build(&config.levels, &config.zones, &[file.into()]);
    let zone = ("zone:a", "zut");
    let root = ("repo", "rit");
    let listed = &BTreeSet::from([file.to_owned()]);
    for (label, test_files, then, now, places, expected) in [
        ("spacing only", listed, "a0", "a1", vec![root], true),
        ("spacing only, no test role", &BTreeSet::new(), "a0", "a1", vec![root], false),
        ("body changed", listed, "a0", "a2", vec![zone], false),
        ("undeclared, placed there before", listed, "a0", "a3", vec![zone], true),
        ("undeclared, newly placed there", listed, "a0", "a3", vec![root], false),
        ("undeclared, one place of two new", listed, "a0", "a3", vec![zone, root], false),
        ("undeclared, placed there neither then nor now", listed, "a0", "a3", vec![("zone:a", "zit")], true),
        ("absent then", listed, "-", "a3", vec![zone], false),
    ] {
        let places: Vec<_> = places.into_iter().map(|(node, level)| (node.to_owned(), level.to_owned())).collect();
        assert_eq!(own_kept(&Repo, top, &config, &tree, test_files, (file, then, now), &places), Ok(expected), "{label}");
    }
}
