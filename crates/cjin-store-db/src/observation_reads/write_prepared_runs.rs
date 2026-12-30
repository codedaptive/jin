use super::record::Record;
use super::save_file_times::save_file_times;
use crate::calls::unmet::Unmet;
use crate::opening::version_set::version_set;
use crate::pruning::remove_standing_on::remove_standing_on;
use crate::support::inputs::Inputs;
use crate::support::predicates::keys;
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_rows::Row;
use cjin_store::{failed_tests, test_kind, FileTime, Forgetting, PendingBuilds, RunnerKinds, SavedRun};

pub(super) struct WritePreparedRuns<'a> {
    pub runs: &'a [SavedRun<'a>],
    pub ids: &'a [String],
    pub files: &'a [FileTime<'a>],
    pub runner: &'a str,
    pub root: &'a str,
    pub tools: &'a [(String, String)],
    pub replaced: &'a [(String, Vec<String>)],
    pub kept: &'a [String],
    pub build: Option<&'a str>,
    pub builds: Option<&'a PendingBuilds>,
    pub ended_ms: Option<i64>,
}

impl<'a> WritePreparedRuns<'a> {
    pub fn rows(&self) -> impl Iterator<Item = &'a Row> + 'a {
        self.runs.iter().flat_map(|run| run.rows.iter().chain(run.group.into_iter().flat_map(|g| g.2)))
    }

    pub fn prepare(&self, inputs: &mut Inputs, kinds: &RunnerKinds) -> Result<Vec<Record>, String> {
        self.runs.iter().zip(self.ids).map(|(run, id)| {
            Record::prepare(run, id, inputs, test_kind(kinds, run.test))
        }).collect()
    }

    pub fn forget(&self, db: &Database, store: &dyn RowStore) -> Result<(), DbError> {
        for (test, keys) in self.replaced {
            for key in keys {
                db.forget_keys(store, test, std::slice::from_ref(key),
                    &Forgetting::replacing(&db.8, self.runs, test, key, self.kept))?;
            }
        }
        Ok(())
    }

    pub fn write(
        &self, db: &Database, store: &dyn RowStore, records: Vec<Record>, own: Option<i64>, unread: &mut Vec<Unmet>,
    ) -> Result<(), DbError> {
        self.forget(db, store)?;
        save_file_times(store, self.files, unread)?;
        if records.is_empty() { return Ok(()) }
        let identity = keys(&["test", "key"]);
        let versions = version_set(store, self.runner, self.root, self.tools, unread)?;
        for record in records {
            record.write(store, &identity, versions, self.build, self.ended_ms, unread)?;
        }
        remove_standing_on(store, &failed_tests(&db.8, self.runs), own, unread)
    }
}
