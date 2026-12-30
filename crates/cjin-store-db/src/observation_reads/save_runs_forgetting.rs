use super::write_prepared_runs::WritePreparedRuns;
use crate::support::predicates::new_id_since;
use crate::Database;
use cjin_store::{FileTime, PendingPublication, SavedRun};

impl Database {
    pub(super) fn save_runs_forgetting(
        &self,
        runs: &[SavedRun],
        runner: &str,
        root: &str,
        tools: &[(String, String)],
        forgets: &[(String, Vec<String>)],
        kept: &[String],
        files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.marked()?;
        let call = if forgets.is_empty() { "save_runs" } else { "save_runs_replacing" };
        let ids: Vec<_> = runs.iter().map(|_| new_id_since(None)).collect();
        let batch = WritePreparedRuns {
            runs, runner, root, tools, replaced: forgets, kept, files, ids: &ids,
            build: self.1.as_deref(), builds: None, ended_ms: None,
        };
        if runs.is_empty() && files.is_empty() {
            if !forgets.is_empty() {
                self.write(call, |store| batch.forget(self, store)).map_err(|e| self.failure(call, e))?;
            }
        } else {
            self.publish_pending(call, &[batch], &[], &[PendingPublication::Run(0)])?;
        }
        Ok(ids)
    }
}
