// codechi:test rit
use crate::fixture::Fixture;
use ccsrv_db::OpenMode;
use cjin_store_db::{open_store, Database};

impl Fixture {
    pub(super) fn store(&self, id: &str) -> Database {
        open_store(&self.0, cjin_store_db::repo_folder_name(id, cfg!(windows)), id, OpenMode::Write).unwrap()
    }
}
