//! Observations in the repository database.
use super::predicates::*;
use super::Database;
use ccsrv_db::int_of;
use ccsrv_db::text_of;
use ccsrv_db::persistence_kit::{Column, StoragePredicate, TypedValue};
use ccsrv_db::Db;
use cjin_store::*;
use std::collections::HashMap;

/// The most prefixes one query names: SQLite nests each `OR` one level deeper and refuses a tree deeper than 1000
/// (ruling 86).
const PREFIXES_AT_ONCE: usize = 100;

impl Observations for Database {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        let mut out = HashMap::new();
        for test in tests {
            out.extend(self.observations_where(Some(&eq("observations", "test", test)))?);
        }
        Ok(out)
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<std::collections::BTreeSet<String>, String> {
        if prefixes.is_empty() {
            return Ok(Default::default());
        }
        let test = || Column::new("observations", "test");
        self.0.read(|store| {
            let mut found = std::collections::BTreeSet::new();
            for batch in prefixes.chunks(PREFIXES_AT_ONCE) {
                let among = batch.iter().map(|prefix| StoragePredicate::And(vec![
                    StoragePredicate::Gte(test(), TypedValue::Text(prefix.clone())),
                    StoragePredicate::Lt(test(), TypedValue::Text(format!("{prefix}{}", char::MAX))),
                ])).collect();
                let failing = StoragePredicate::And(vec![
                    StoragePredicate::Or(among),
                    StoragePredicate::Neq(Column::new("observations", "outcome"), TypedValue::Text("pass".into())),
                    StoragePredicate::Eq(Column::new("observations", "forgotten"), TypedValue::Int(0)),
                ]);
                let rows = store.query("observations", Some(&failing), &[], None, None).map_err(Db::kit)?;
                found.extend(rows.iter().map(|row| text_of(row, "test")));
            }
            Ok(found)
        }).map_err(|e| e.to_string())
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.0.read(|store| {
            let which = eq("outputs", "id", id);
            let rows = store.query("outputs", Some(&which), &[], None, None).map_err(Db::kit)?;
            Ok(rows.first().map(|row| text_of(row, "text")))
        }).map_err(|e| e.to_string())
    }

    /// Every result that did not pass removes, in the same transaction, the receipts that stood on its test and every
    /// receipt above them (ruling 35).
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        if runs.is_empty() { return Ok(vec![]); }
        let ids: Vec<_> = runs.iter().map(|_| new_id()).collect();
        let identity = keys(&["test", "key"]);
        let rows_of = || runs.iter().flat_map(|run| run.rows.iter().chain(run.group.into_iter().flat_map(|g| g.2))).cloned().collect();
        let failed: Vec<&str> = runs.iter().filter(|run| run.outcome != "pass").map(|run| run.test).collect();
        self.publish(rows_of, |inputs| {
            runs.iter().zip(&ids).map(|(run, id)| super::record::Record::prepare(run, id, inputs))
                .collect::<Result<Vec<_>, _>>()
        }, |store, records| {
            for record in records {
                record.write(store, &identity)?;
            }
            super::receipts::remove_standing_on(store, &failed)
        })?;
        Ok(ids)
    }

    /// Marks every observation of `test` under each of `keys` (its registrations that match the tree) forgotten,
    /// in one transaction; returns how many.
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.0
            .write(|store| {
                let mut count = 0;
                for key in keys {
                    let which = all_eq("observations", &[("test", test), ("key", key)]);
                    count += store.update("observations", values(&[], &[("forgotten", 1)]), &which).map_err(Db::kit)?;
                }
                Ok(count)
            })
            .map_err(|e| e.to_string())
    }
}

impl Database {
    /// The observations that are not forgotten, of the tests `which` selects (every test when None), oldest first.
    fn observations_where(&self, which: Option<&StoragePredicate>) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        self.0
            .read(|store| {
                let mut out: HashMap<(String, String), Vec<Observation>> = HashMap::new();
                let mut rows = store.query("observations", which, &[], None, None).map_err(Db::kit)?;
                rows.sort_by_key(|r| int_of(r, "time"));
                for row in rows.into_iter().filter(|row| int_of(row, "forgotten") == 0) {
                    let observation = Observation { id: text_of(&row, "id"), outcome: text_of(&row, "outcome") };
                    out.entry((text_of(&row, "test"), text_of(&row, "key"))).or_default().push(observation);
                }
                Ok(out)
            })
            .map_err(|e| e.to_string())
    }
}
