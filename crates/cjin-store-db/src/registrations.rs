//! Registrations in the repository database.
use super::predicates::*;
use super::Database;
use ccsrv_db::int_of;
use ccsrv_db::text_of;
use ccsrv_db::Db;
use cjin_rows::Row;
use cjin_store::*;
use std::collections::HashMap;
impl RegistrationIndex for Database {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        let mut out = Registrations::default();
        for name in tests {
            let selected = self.registrations_where(Some(name))?;
            out.by_test.extend(selected.by_test);
            out.latest_key.extend(selected.latest_key);
            out.duration_ms.extend(selected.duration_ms);
        }
        Ok(out)
    }
    /// The rows of one registration.
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.0
            .read(|store| {
                let mut saved = None;
                self.visit(store, "test", &[("owner", test), ("key", key)], |_, ids, rows| {
                    saved = Some(ids.iter().map(|&i| rows[i].clone()).collect());
                })?;
                if let Some(rows) = saved { return Ok(rows); }
                let which = all_eq("registration_rows", &[("test", test), ("key", key)]);
                let rows = store.query("registration_rows", Some(&which), &[], None, None).map_err(Db::kit)?;
                Ok(rows.iter().map(|r| Row::new(&text_of(r, "kind"), text_of(r, "name"), text_of(r, "hash"))).collect())
            })
            .map_err(|e| e.to_string())
    }
}

impl Database {
    fn registrations_where(&self, test: Option<&str>) -> Result<Registrations, String> {
        self.0
            .read(|store| {
                let mut out = Registrations::default();
                let which = |table| test.map(|name| eq(table, "test", name));
                for row in store.query("registration_rows", which("registration_rows").as_ref(), &[], None, None).map_err(Db::kit)? {
                    let r = Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash"));
                    out.by_test.entry(text_of(&row, "test")).or_default().entry(text_of(&row, "key")).or_default().push(r);
                }
                let owner = test.map(|name| ("owner", name));
                self.visit(store, "test", owner.as_slice(), |owners, ids, rows| {
                    for (test, key) in owners {
                        let inputs = ids.iter().map(|&i| rows[i].clone()).collect();
                        out.by_test.entry(test).or_default().insert(key, inputs);
                    }
                })?;
                let mut latest: HashMap<String, i64> = HashMap::new();
                for row in store.query("registrations", which("registrations").as_ref(), &[], None, None).map_err(Db::kit)? {
                    let (test, time) = (text_of(&row, "test"), int_of(&row, "time"));
                    out.by_test.entry(test.clone()).or_default().entry(text_of(&row, "key")).or_default();
                    if latest.get(&test).map_or(true, |t| time >= *t) {
                        latest.insert(test.clone(), time);
                        out.latest_key.insert(test.clone(), text_of(&row, "key"));
                        out.duration_ms.insert(test, int_of(&row, "duration_ms"));
                    }
                }
                Ok(out)
            })
            .map_err(|e| e.to_string())
    }
}
