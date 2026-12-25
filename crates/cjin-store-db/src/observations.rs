use super::forget_keys::forget_keys;
use super::observation_of::observation_of;
use super::output_of::output_of;
use super::predicates::eq;
use super::upsert_findings::upsert_findings;
use super::Database;
use ccsrv_db::persistence_kit::{Column, StoragePredicate, TypedValue};
use ccsrv_db::{int_of, text_of, Db};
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
                    if classify_outcome(text_of(row, "outcome"), || {
                        output_of(store, &text_of(row, "id")).map(|r| r.unwrap_or_default())
                    })? != StoredOutcome::Skip {
                        found.insert(text_of(row, "test"));
                    } else {
                        pending.insert(text_of(row, "test"));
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
                matches!(newest, Newest::Unusable).then_some(test)
            }));
            Ok(found)
        }).map_err(|e| self.failure("unsettled_among", e))
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.read("output_for", |store| output_of(store, id))
            .map_err(|e| self.failure("output_for", e))?
    }

    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        self.read("observation_of", |store| observation_of(store, id))
            .map_err(|e| self.failure("observation_of", e))
    }

    fn save_run(&self, run: &SavedRun) -> Result<String, String> {
        self.refuse_read_only("save_run")?;
        self.save_runs(std::slice::from_ref(run))?.pop().ok_or_else(|| "missing result id".into())
    }

    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.refuse_read_only("save_runs")?;
        self.save_runs_forgetting(runs, "", "", &[], &[], &[])
    }

    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
    ) -> Result<Vec<String>, String> {
        self.refuse_read_only("save_runs_made_with")?;
        self.save_runs_forgetting(runs, runner, root, tools, &[], &[])
    }

    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)], replaced: &[(String, Vec<String>)], kept: &[String],
    ) -> Result<Vec<String>, String> {
        self.refuse_read_only("save_runs_replacing")?;
        self.save_runs_forgetting(runs, runner, root, tools, replaced, kept)
    }

    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.write("forget_test", |store| {
            let forgotten = forget_keys(store, test, keys, &Forgetting::all())?;
            if let Some(message) = because.filter(|_| forgotten > 0) {
                upsert_findings(store, &[Finding::Event {
                    kind: "forgotten", test, files: Vec::new(), message: message.into(),
                }])?;
            }
            Ok(forgotten)
        }).map_err(|e| self.failure("forget_test", e))
    }

    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        self.write("forget_passes", |store| {
            let mut count = 0;
            for (test, keys) in tests {
                count += forget_keys(store, test, keys, &Forgetting::passes())?;
            }
            Ok(count)
        }).map_err(|e| self.failure("forget_passes", e))
    }
}

impl Database {
    fn observations_where(&self, which: Option<&StoragePredicate>) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        self.read("observations_of", |store| {
                let mut out: HashMap<(String, String), Vec<Observation>> = HashMap::new();
                let mut rows = store.query("observations", which, &[], None, None).map_err(Db::kit)?;
                rows.sort_by_key(|r| int_of(r, "time"));
                for row in rows.into_iter().filter(|row| int_of(row, "forgotten") == 0) {
                    let observation = Observation { id: text_of(&row, "id"), outcome: text_of(&row, "outcome") };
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
