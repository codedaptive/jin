// codechi:test zit
use super::declaration_edits;
use cjin_cases::RunnerConfig;
use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
use cjin_runner::RunFault;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::os::unix::net::UnixListener;
use std::path::Path;

const OLD: &str = "0123456789abcdef0123456789abcdef01234567";
const NEW: &str = "89abcdef0123456789abcdef0123456789abcdef";

struct Repo {
    blobs_read: Cell<bool>,
}

impl Repository for Repo {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
    fn files(&self, _: &Path) -> Result<Files, RunFault> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }

    fn blobs(&self, _: &Path, _: &[String]) -> Result<BTreeMap<String, Vec<u8>>, RunFault> {
        self.blobs_read.set(true);
        Ok(BTreeMap::from([
            (OLD.into(), b"fn x() {}\n".to_vec()),
            (NEW.into(), b"// codechi:test zut\nfn x() {}\n".to_vec()),
        ]))
    }
}

#[test]
fn declaration_edits_blob_or_disk() {
    let top = std::env::temp_dir().join(format!("declaration_edits_blob_or_disk-{}", std::process::id()));
    let edits = ["a.rs", "b.rs"].map(|file| (file.into(), OLD.into(), NEW.into()));
    for (root, expected, reads_blobs) in [
        ("", BTreeMap::from([("a.rs".into(), false)]), true),
        ("other", BTreeMap::new(), false),
    ] {
        let repo = Repo { blobs_read: Cell::new(false) };
        let runners = [RunnerConfig { name: "cargo".into(), kind: "cargo".into(), roots: vec![root.into()], program: None }];
        std::fs::create_dir(&top).unwrap();
        let socket = UnixListener::bind(top.join("a.rs"));
        std::fs::write(top.join("b.rs"), "fn y() {}\n").unwrap();
        let result = declaration_edits(&repo, &top, &runners, &edits);
        std::fs::remove_dir_all(&top).unwrap();
        socket.unwrap();
        assert_eq!(result, Ok(expected), "root {root:?}");
        assert_eq!(repo.blobs_read.get(), reads_blobs, "root {root:?}");
    }
}
