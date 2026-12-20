use super::output_of::output_of;
use super::predicates::*;
use super::Database;
use ccsrv_db::int_of;
use ccsrv_db::text_of;
use ccsrv_db::persistence_kit::{Column, StoragePredicate, TypedValue};
use ccsrv_db::Db;
use cjin_store::*;
use std::collections::{HashMap, HashSet};

const PREFIXES_AT_ONCE: usize = 100;

impl Observations for Database {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        self.check("observations_of", std::time::Instant::now())?;
        let mut out = HashMap::new();
        for test in tests {
            out.extend(self.observations_where(Some(&eq("observations", "test", test)))?);
        }
        Ok(out)
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<std::collections::BTreeSet<String>, String> {
        self.check("unsettled_among", std::time::Instant::now())?;
        if prefixes.is_empty() {
            return Ok(Default::default());
        }
        self.read("unsettled_among", |store| {
            let mut found = std::collections::BTreeSet::new();
            let mut pending = HashSet::new();
            for batch in prefixes.chunks(PREFIXES_AT_ONCE) {
                let candidates = unforgotten(batch, StoragePredicate::Neq(
                    Column::new("observations", "outcome"), TypedValue::Text("pass".into()),
                ));
                let rows = store.query("observations", Some(&candidates), &[], None, None).map_err(Db::kit)?;
                for row in &rows {
                    if !cjin_rows::skip(&text_of(row, "outcome"), || {
                        output_of(store, &text_of(row, "id")).map(|r| r.unwrap_or_default())
                    })? {
                        found.insert(text_of(row, "test"));
                    } else {
                        pending.insert(text_of(row, "test"));
                    }
                }
            }
            for batch in prefixes.chunks(PREFIXES_AT_ONCE) {
                let passes = unforgotten(batch, eq("observations", "outcome", "pass"));
                let rows = store.query_projected("observations", &["test"], Some(&passes), &[], None, None)
                    .map_err(Db::kit)?;
                pending.extend(rows.iter().map(|row| text_of(row, "test")));
            }
            let names: Vec<_> = pending.iter().filter(|name| !found.contains(*name)).map(String::as_str).collect();
            for chunk in names.chunks(super::inputs::CHUNK) {
                found.extend(self.latest_keys_chunk(store, chunk)?.into_iter().filter_map(|(test, newest)| {
                    matches!(newest, Newest::Unusable).then_some(test)
                }));
            }
            Ok(found)
        }).map_err(|e| self.failure("unsettled_among", e))
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.read("output_for", |store| output_of(store, id))
            .map_err(|e| self.failure("output_for", e))?
    }

    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.save_runs_made_with(runs, "", &[("cjin".into(), cjin_rows::jin_build().into())])
    }

    fn save_runs_made_with(&self, runs: &[SavedRun], runner: &str, tools: &[(String, String)]) -> Result<Vec<String>, String> {
        self.marked()?;
        if runs.is_empty() { return Ok(vec![]); }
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
        }, |store, records, replaced| {
            let versions = super::version_set::version_set(store, runner, tools)?;
            for record in records {
                record.write(store, &identity, versions)?;
            }
            super::remove_standing_on::remove_standing_on(store, &failed)?;
            super::sweep_sets::sweep_sets(store, replaced.iter().cloned().collect())
        }).map_err(|e| self.failure("save_runs", e))?;
        Ok(ids)
    }

    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.write("forget_test", |store| {
                let mut count = 0;
                for key in keys {
                    let which = all_eq("observations", &[("test", test), ("key", key)]);
                    count += store.update("observations", values(&[], &[("forgotten", 1)]), &which).map_err(Db::kit)?;
                }
                Ok(count)
            })
            .map_err(|e| self.failure("forget_test", e))
    }
}

impl Database {
    fn observations_where(&self, which: Option<&StoragePredicate>) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        self.read("observations_of", |store| {
                let mut out: HashMap<(String, String), Vec<Observation>> = HashMap::new();
                let mut rows = store.query("observations", which, &[], None, None).map_err(Db::kit)?;
                rows.retain(|row| int_of(row, "forgotten") == 0);
                let ids = rows.iter().map(|row| int_of(row, "versions")).filter(|&id| id != 0).collect();
                let builds = super::builds_of::builds_of(store, &ids)?;
                rows.sort_by_key(|r| int_of(r, "time"));
                for row in rows {
                    let observation = Observation {
                        id: text_of(&row, "id"), outcome: text_of(&row, "outcome"),
                        cjin: builds.get(&int_of(&row, "versions")).cloned(),
                    };
                    out.entry((text_of(&row, "test"), text_of(&row, "key"))).or_default().push(observation);
                }
                Ok(out)
            })
            .map_err(|e| self.failure("observations_of", e))
    }
}

fn unforgotten(batch: &[String], outcome: StoragePredicate) -> StoragePredicate {
    let test = || Column::new("observations", "test");
    let among = batch.iter().map(|prefix| StoragePredicate::And(vec![
        StoragePredicate::Gte(test(), TypedValue::Text(prefix.clone())),
        StoragePredicate::Lt(test(), TypedValue::Text(format!("{prefix}{}", char::MAX))),
    ])).collect();
    StoragePredicate::And(vec![
        StoragePredicate::Or(among),
        outcome,
        StoragePredicate::Eq(Column::new("observations", "forgotten"), TypedValue::Int(0)),
    ])
}
