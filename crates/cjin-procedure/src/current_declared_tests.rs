// codechi:test zut
use super::current_declared;
use crate::Declared;
use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
use cjin_runner::RunFault;
use std::collections::BTreeMap;
use std::os::unix::net::UnixListener;
use std::path::Path;

const SOCKET_BLOB: &str = "0123456789abcdef0123456789abcdef01234567";

struct Repo;

impl Repository for Repo {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
    fn files(&self, _: &Path) -> Result<Files, RunFault> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }

    fn blobs(&self, _: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, RunFault> {
        Ok(ids.iter().filter(|id| id.as_str() == SOCKET_BLOB)
            .map(|id| (id.clone(), b"// codechi:test zit\n".to_vec())).collect())
    }
}

#[test]
fn current_declared_reads_a_regular_file_and_asks_the_repository_for_a_socket() {
    let top = std::env::temp_dir().join(format!("current_declared-{}", std::process::id()));
    std::fs::create_dir(&top).unwrap();
    std::fs::write(top.join("a.rs"), "// codechi:test zut\nfn x() {}\n").unwrap();
    let socket = UnixListener::bind(top.join("b.rs"));
    let states = BTreeMap::from([("a.rs".into(), "aa11".into()), ("b.rs".into(), SOCKET_BLOB.into())]);
    let current = current_declared(&Repo, &top, &["zut".into()], &states);
    std::fs::remove_dir_all(&top).unwrap();
    socket.unwrap();
    assert_eq!(
        current,
        Ok(BTreeMap::from([
            ("a.rs".into(), Declared::Listed("zut".into())),
            ("b.rs".into(), Declared::Unlisted("zit".into())),
        ]))
    );
}
