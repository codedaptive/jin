// codechi:test zut
use crate::sparse_paths::sparse_paths;
use cjin_repo::{FileStates, Files, Repository};
use std::collections::BTreeSet;
use std::path::Path;

struct Sparse(Result<BTreeSet<String>, String>);

impl Repository for Sparse {
    fn files(&self, _: &Path) -> Result<Files, String> {
        Ok(Files { tracked: BTreeSet::from(["tests/a".into(), "tests/b".into()]), ..Files::default() })
    }

    fn left_out_files(&self, _: &Path) -> Result<BTreeSet<String>, String> { self.0.clone() }
    fn file_states(&self, _: &Path) -> Result<FileStates, String> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, String> { unreachable!() }
}

#[test]
fn names_only_wholly_missing_folders_and_propagates_read_errors() {
    let set = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    for (label, absent, expected) in [
        ("partial", Ok(set(&["tests/a"])), Ok((set(&["tests/a"]), set(&["tests/a", "tests/b"]), set(&[])))),
        ("whole", Ok(set(&["tests/a", "tests/b"])),
            Ok((set(&["tests/a", "tests/b"]), set(&["tests/a", "tests/b"]), set(&["tests"])))),
        ("error", Err("unavailable".into()), Err("4:unavailable".into())),
    ] {
        assert_eq!(sparse_paths(&Sparse(absent), Path::new("/work")), expected, "{label}");
    }
}
