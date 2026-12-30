use crate::support::predicates::{keys, new_id_since};
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_store::{failed_tests, test_kind, CallState, FileTime, Forgetting, Held, SavedRun};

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
        let forget = |store: &dyn RowStore| -> Result<(), DbError> {
            for (test, keys) in forgets {
                for key in keys {
                    self.forget_keys(
                        store, test, std::slice::from_ref(key), &Forgetting::replacing(&self.8, runs, test, key, kept),
                    )?;
                }
            }
            Ok(())
        };
        if runs.is_empty() && files.is_empty() {
            if !forgets.is_empty() {
                self.write(call, forget).map_err(|e| self.failure(call, e))?;
            }
            return Ok(vec![]);
        }
        let ids: Vec<_> = runs.iter().map(|_| new_id_since(None)).collect();
        let identity = keys(&["test", "key"]);
        let rows_of = || runs.iter().flat_map(|run| run.rows.iter().chain(run.group.into_iter().flat_map(|g| g.2))).cloned().collect();
        let failed = failed_tests(&self.8, runs);
        let own = match &*self.call_state() {
            CallState::Open(_, id) => Some(*id),
            _ => None,
        };
        self.publish(call, std::time::Instant::now(), rows_of, |inputs| {
            runs.iter().zip(&ids).map(|(run, id)| super::record::Record::prepare(run, id, inputs, test_kind(&self.8, run.test)))
                .collect::<Result<Vec<_>, _>>()
        }, |_, records, _| Ok(Some(records)), |store, records, replaced| {
            forget(store)?;
            let mut unread = vec![];
            let written = super::save_file_times::save_file_times(store, files, &mut unread).and_then(|()| {
                if records.is_empty() { return Ok(()) }
                let versions = crate::opening::version_set::version_set(store, runner, root, tools, &mut unread)?;
                for record in records {
                    record.write(store, &identity, versions, self.1.as_deref(), &mut unread)?;
                }
                crate::pruning::remove_standing_on::remove_standing_on(store, &failed, own, &mut unread)
            });
            self.meet(unread);
            written?;
            let mut unread = vec![];
            let swept = crate::pruning::sweep_sets::sweep_sets(store, replaced.clone(), &mut unread);
            self.meet(unread);
            swept?;
            Ok(Held { results: ids.clone(), ..Held::default() })
        }).map_err(|e| self.failure(call, e))?;
        Ok(ids)
    }
}
