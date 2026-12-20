use super::forget_in::forget_in;
use super::predicates::{keys, new_id};
use super::Database;
use cjin_store::{Forgetting, SavedRun};

impl Database {
    pub(super) fn save_runs_forgetting(
        &self, runs: &[SavedRun], runner: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String],
    ) -> Result<Vec<String>, String> {
        self.marked()?;
        if runs.is_empty() && replaced.is_empty() { return Ok(vec![]); }
        let ids: Vec<_> = runs.iter().map(|_| new_id()).collect();
        let identity = keys(&["test", "key"]);
        let rows_of = || runs.iter().flat_map(|run| run.rows.iter().chain(run.group.into_iter().flat_map(|g| g.2))).cloned().collect();
        let failed: Vec<&str> = runs.iter().filter(|run| {
            let Ok(skipped) = cjin_rows::skip(run.outcome, || Ok::<_, std::convert::Infallible>([run.output]));
            run.outcome != "pass" && !skipped
        }).map(|run| run.test).collect();
        self.publish("save_runs", rows_of, |inputs| {
            runs.iter().zip(&ids).map(|(run, id)| super::record::Record::prepare(run, id, inputs))
                .collect::<Result<Vec<_>, _>>()
        }, |store, records, replaced_sets| {
            for (test, keys) in replaced {
                forget_in(store, test, keys, &Forgetting::replacing(runs, test, kept))?;
            }
            if records.is_empty() { return Ok(()); }
            let versions = super::version_set::version_set(store, runner, tools)?;
            for record in records {
                record.write(store, &identity, versions)?;
            }
            super::remove_standing_on::remove_standing_on(store, &failed)?;
            super::sweep_sets::sweep_sets(store, replaced_sets.iter().cloned().collect())
        }).map_err(|e| self.failure("save_runs", e))?;
        Ok(ids)
    }
}
