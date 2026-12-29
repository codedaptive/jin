// codechi:test zut
use crate::declaration_free_code::declaration_free_code;
use cjin_cases::{FileRole::{ProductWithTests, TestFile}, FileRoles};
use cjin_repo::{FileStates, Repository};
use cjin_runner::RunFault;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::Path;

const PLAIN: &str = "ce013625030ba8dba906f756967f9e9ca394464a";
const ZUT: &str = "1ea34f1057d6bb4b0d9e693080d0473b22a94e86";
pub(crate) const ZIT: &str = "d90349088629f4f43b1d6bd83bdef4b36e65b2f3";
pub(crate) const CHANGED: &str = "3522bd9035655e805256faaf8af4e275c7296eff";
pub(crate) const FREE: &str = "c57a67c005e6a38b857a30e514b46885e6fec1a0d3aafef01ba3dbacc229c55e";
pub(crate) const ORIGINAL: &str = "1205af7055e073bfbee2ad38022d6811120ee45b20f56c14c99285aaeacca9b2";

#[derive(Default)]
pub(crate) struct Blobs(pub Cell<usize>);

impl Repository for Blobs {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> cjin_repo::CommitAnswer { unreachable!() }
    fn files(&self, _: &Path) -> Result<cjin_repo::Files, RunFault> { unreachable!() }
    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }
    fn blobs(&self, _: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, RunFault> {
        self.0.set(self.0.get() + 1);
        Ok(ids.iter().filter_map(|id| {
            let text = match id.as_str() {
                PLAIN => "hello\n",
                ZUT => "# codechi:test zut\nhello\n",
                ZIT => "# codechi:test zit\nhello\n",
                CHANGED => "# codechi:test zit\nworld\n",
                _ => return None,
            };
            Some((id.clone(), text.as_bytes().to_vec()))
        }).collect())
    }
}

#[test]
fn only_test_file_declarations_drop_out_of_the_root_code() {
    for (role, id, other, expected, batches) in [
        (TestFile, PLAIN, "-", FREE, 1),
        (TestFile, ZUT, "-", FREE, 1),
        (TestFile, ZIT, "-", FREE, 1),
        (TestFile, CHANGED, "-", "8bdf74031b95b01b94caef3a63bdd73f6dcb08a200713e2ba7eafc27d04f765e", 1),
        (ProductWithTests, ZUT, "-", "8238d6f1488f3f5cbab70c4843e28228ddecf0cdb7a656c2bf0f1dc47c5e4388", 0),
        (ProductWithTests, ZIT, "-", ORIGINAL, 0),
        (TestFile, ZIT, CHANGED, "d8eaf4f79c7d01bf31bc6ff2261c664bc26040845620d12b174ab99c75446231", 1),
    ] {
        let repo = Blobs::default();
        let states = FileStates([("a/test.py".into(), format!("{id}+x")), ("a/s.py".into(), other.into()),
            ("ab/s.py".into(), CHANGED.into())].into());
        let roles = FileRoles([("a/test.py".into(), role), ("a/s.py".into(), TestFile), ("ab/s.py".into(), TestFile)].into());
        let actual = declaration_free_code(&repo, Path::new("/missing-worktree"), &states, "a", &roles);
        assert_eq!(actual.as_deref(), Ok(expected), "{role:?}, {id}, {other}");
        assert_eq!(repo.0.get(), batches, "{role:?}, {id}, {other}");
    }
}
