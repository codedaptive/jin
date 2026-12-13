//! Every observation not forgotten.

use ccsrv_db::{text_of, Db};
use std::collections::HashMap;

/// One run's outcome and its id.
#[derive(Debug, Clone)]
pub struct Observation {
    pub id: String,
    pub outcome: String,
}

/// The observations of each (test, key) that are not forgotten, oldest first.
pub fn all_observations(db: &Db) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
    db.read(|store| {
        let mut out: HashMap<(String, String), Vec<Observation>> = HashMap::new();
        let mut rows = store.query("observations", None, &[], None, None).map_err(Db::kit)?;
        rows.sort_by_key(|r| ccsrv_db::int_of(r, "time"));
        for row in rows {
            if ccsrv_db::int_of(&row, "forgotten") != 0 {
                continue;
            }
            let observation = Observation { id: text_of(&row, "id"), outcome: text_of(&row, "outcome") };
            out.entry((text_of(&row, "test"), text_of(&row, "key"))).or_default().push(observation);
        }
        Ok(out)
    })
    .map_err(|e| e.to_string())
}
