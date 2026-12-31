use crate::observed::observed_in;
use crate::support::predicates::eq;
use crate::support::set_cache::SetCache;
use crate::Database;
use ccsrv_db::Db;
use cjin_store::Recorded;
use std::collections::HashMap;

impl Database {
    pub(super) fn observations_where(&self, test: &str) -> Result<HashMap<(String, String), Vec<Recorded>>, String> {
        self.read("observations_of", |store| {
            let which = eq("observations", "test", test);
            let rows = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
            let registrations = self.registrations_where(store, test, &mut SetCache::default())?;
            observed_in(store, &rows, &registrations.unreadable_inputs, &self.8)
        }).map_err(|e| self.failure("observations_of", e))
    }
}
