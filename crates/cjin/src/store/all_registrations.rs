//! Every stored registration.

use crate::rows::Row;
use ccsrv_db::{int_of, text_of, Db};
use std::collections::{BTreeMap, HashMap};

/// Each test's registrations (key to rows) and its last duration in milliseconds.
#[derive(Default)]
pub struct Registrations {
    pub by_test: HashMap<String, BTreeMap<String, Vec<Row>>>,
    pub duration_ms: HashMap<String, i64>,
}

/// Every registration in the database, read in one pass.
pub fn all_registrations(db: &Db) -> Result<Registrations, String> {
    db.read(|store| {
        let mut out = Registrations::default();
        for row in store.query("registration_rows", None, &[], None, None).map_err(Db::kit)? {
            let r = Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash"));
            out.by_test.entry(text_of(&row, "test")).or_default().entry(text_of(&row, "key")).or_default().push(r);
        }
        let mut latest: HashMap<String, i64> = HashMap::new();
        for row in store.query("registrations", None, &[], None, None).map_err(Db::kit)? {
            let (test, time) = (text_of(&row, "test"), int_of(&row, "time"));
            out.by_test.entry(test.clone()).or_default().entry(text_of(&row, "key")).or_default();
            if latest.get(&test).map_or(true, |t| time >= *t) {
                latest.insert(test.clone(), time);
                out.duration_ms.insert(test, int_of(&row, "duration_ms"));
            }
        }
        Ok(out)
    })
    .map_err(|e| e.to_string())
}
