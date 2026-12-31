use super::{forget_keys::mark_rows, live_row::live_row, observation_of::observation_of};
use crate::{observed::{observed_in, output_rows, output_text}, support::{output_of::output_of, predicates::eq}};
use crate::{calls::{readable_call::TypedRow, unmet::{unread_stored, LEFT_AS_IT_IS}}, reads::upsert_findings::upsert_findings, Database};
use ccsrv_db::{persistence_kit::{Column, StoragePredicate, TypedValue}, text_of, Db, DbError};
use cjin_store::*;
use std::collections::{BTreeSet, HashMap, HashSet};

const PREFIXES_AT_ONCE: usize = 100;

impl Observations for Database {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Recorded>>, String> {
        self.check("observations_of", std::time::Instant::now())?;
        let mut out = HashMap::new();
        for test in tests {
            out.extend(self.observations_where(test)?);
        }
        Ok(out)
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.check("unsettled_among", std::time::Instant::now())?;
        if prefixes.is_empty() { return Ok(Default::default()) }
        self.read("unsettled_among", |store| {
            let mut found = BTreeSet::new();
            let mut pending = HashSet::new();
            for batch in prefixes.chunks(PREFIXES_AT_ONCE) {
                let candidates = unforgotten(batch, StoragePredicate::Neq(
                    Column::new("observations", "outcome"), TypedValue::Text("pass".into()),
                ));
                let rows = store.query("observations", Some(&candidates), &[], None, None).map_err(Db::kit)?;
                let outputs = output_rows(store, &rows)?;
                for row in &rows {
                    let test = text_of(row, "test");
                    if classify_outcome(test_kind(&self.8, &test), text_of(row, "outcome"), &test, || {
                        Ok::<_, DbError>(output_text(output_of(row, &outputs)).ok())
                    })? != StoredOutcome::Skip {
                        found.insert(test);
                    } else {
                        pending.insert(test);
                    }
                }
                let rows = store.query("observations", Some(&among(batch)), &[], None, None).map_err(Db::kit)?;
                for ((test, _), records) in observed_in(store, &rows, &HashMap::new(), &self.8)? {
                    if records.iter().any(|record| matches!(record, Recorded::Damaged(_))) {
                        found.insert(test);
                    }
                }
            }
            for batch in prefixes.chunks(PREFIXES_AT_ONCE) {
                pending.extend(
                    store.query_projected(
                        "observations", &["test"],
                        Some(&unforgotten(batch, eq("observations", "outcome", "pass"))),
                        &[], None, None,
                    ).map_err(Db::kit)?
                    .iter().map(|row| text_of(row, "test")),
                );
            }
            let remaining: Vec<_> = pending.iter()
                .filter(|name| !found.contains(*name))
                .map(String::as_str)
                .collect();
            found.extend(self.latest_keys_in(store, &remaining)?.into_iter().filter_map(|(test, newest)| {
                matches!(newest, Newest::Unusable(_)).then_some(test)
            }));
            Ok(found)
        }).map_err(|e| self.failure("unsettled_among", e))
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.read("output_for", |store| {
            let Some(row) = live_row(store, id)? else { return Ok(Ok(None)) };
            let outputs = output_rows(store, std::slice::from_ref(&row))?;
            Ok(output_text(output_of(&row, &outputs)).map(|text| Some(text.into())))
        }).map_err(|e| self.failure("output_for", e))?
    }

    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        self.read("observation_of", |store| observation_of(store, id, &self.8))
            .map_err(|e| self.failure("observation_of", e))
    }

    fn save_run(&self, run: &SavedRun, files: &[FileTime<'_>]) -> Result<String, String> {
        self.refuse_read_only("save_run")?;
        self.save_runs(std::slice::from_ref(run), files)?.pop().ok_or_else(|| "missing result id".into())
    }

    fn save_runs(&self, runs: &[SavedRun], files: &[FileTime<'_>]) -> Result<Vec<String>, String> {
        self.refuse_read_only("save_runs")?;
        self.save_runs_forgetting(runs, "", "", &[], &[], &[], files)
    }

    fn save_runs_made_with(&self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        files: &[FileTime<'_>]) -> Result<Vec<String>, String> {
        self.refuse_read_only("save_runs_made_with")?;
        self.save_runs_forgetting(runs, runner, root, tools, &[], &[], files)
    }

    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.refuse_read_only("save_runs_replacing")?;
        self.save_runs_forgetting(runs, runner, root, tools, replaced, kept, files)
    }

    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.write_holding("forget_test", Self::marked, |store, unread| {
            let forgotten = self.forget_keys(store, test, keys, &Forgetting::all())?;
            if let Some(message) = because.filter(|_| forgotten > 0) {
                upsert_findings(store, &[Finding::Event {
                    kind: "forgotten", test, files: Vec::new(), message: message.into(),
                }], unread)?;
            }
            Ok((forgotten, Some(cjin_store::Held::default())))
        }).map_err(|e| self.failure("forget_test", e))
    }

    fn clear_tests(&self, tests: &[String]) -> Result<usize, String> {
        self.write_holding("clear_tests", Self::marked, |store, unread| {
            let mut count = 0;
            for test in tests {
                let rows = store.query("observations", Some(&eq("observations", "test", test)), &[], None, None).map_err(Db::kit)?;
                unread.extend(rows.iter().filter_map(|row| row.int_in("serial", "serial").err().map(|why| {
                    unread_stored("observations", vec![row.get("id").cloned()], test, LEFT_AS_IT_IS, &why)
                })));
                count += mark_rows(store, &rows, &Forgetting::every())?;
            }
            Ok((count, Some(Held::default())))
        }).map_err(|e| self.failure("clear_tests", e))
    }
}

fn among(batch: &[String]) -> StoragePredicate {
    let test = || Column::new("observations", "test");
    StoragePredicate::Or(batch.iter().map(|prefix| StoragePredicate::And(vec![
        StoragePredicate::Gte(test(), TypedValue::Text(prefix.clone())),
        StoragePredicate::Lt(test(), TypedValue::Text(format!("{prefix}{}", char::MAX))),
    ])).collect())
}

fn unforgotten(batch: &[String], outcome: StoragePredicate) -> StoragePredicate {
    StoragePredicate::And(vec![
        among(batch),
        outcome,
        StoragePredicate::Eq(Column::new("observations", "forgotten"), TypedValue::Int(0)),
    ])
}

#[cfg(test)]
#[path = "observations_tests.rs"]
mod tests;
