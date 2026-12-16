//! Lookup by registration, group, and worktree path.
use super::*;
use std::collections::BTreeSet;
impl RegistrationIndex for Memory {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        self.registrations_where(Some(tests))
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        Ok(self.0.lock().unwrap().rows.get(&(test.into(), key.into())).cloned().unwrap_or_default())
    }
}
impl Paths for Memory {
    fn groups_of(&self, wanted: &[Key]) -> Result<HashMap<Key, Vec<Row>>, String> {
        let state = self.0.lock().unwrap();
        Ok(wanted.iter().filter_map(|key| state.groups.get(key).map(|rows| (key.clone(), rows.clone()))).collect())
    }
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<Key>, String> {
        self.readers_of(cjin_rows::WT, name, hash, false)
    }
    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<Key>, String> {
        self.readers_of(kind, name, None, kind != cjin_rows::OUT)
    }
    fn built_from(&self, kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<Key>, String> {
        self.readers_of(kind, name, hash, false)
    }
}

impl Memory {
    /// The registrations holding a row of `kind` and `name` (at `hash`), directly or through a group; with `observed`,
    /// never through a group of what a test is built from (ruling 69).
    fn readers_of(&self, kind: &str, name: &str, hash: Option<&str>, observed: bool) -> Result<BTreeSet<Key>, String> {
        let state = self.0.lock().unwrap();
        let matches = |r: &Row| r.kind == kind && r.name == name && hash.is_none_or(|h| h == r.hash);
        let reads = |r: &Row| {
            matches(r)
                || r.kind == cjin_rows::GROUP && !(observed && cjin_rows::is_build_group(r))
                    && state.groups.get(&(r.name.clone(), r.hash.clone())).is_some_and(|g| g.iter().any(matches))
        };
        Ok(state.rows.iter().filter(|(_, rows)| rows.iter().any(reads)).map(|(k, _)| k.clone()).collect())
    }
}

impl Memory {
    fn registrations_where(&self, tests: Option<&[String]>) -> Result<Registrations, String> {
        let state = self.0.lock().map_err(|e| e.to_string())?;
        let mut out = Registrations::default();
        let mut latest = HashMap::new();
        for ((test, key), rows) in selected(&state.rows, tests) {
            out.by_test.entry(test.clone()).or_default().insert(key.clone(), rows.clone());
            let (duration, time) = state.index[&(test.clone(), key.clone())];
            let prev = latest.entry(test).or_insert(0);
            if time > *prev {
                *prev = time;
                out.latest_key.insert(test.clone(), key.clone());
                out.duration_ms.insert(test.clone(), duration);
            }
        }
        Ok(out)
    }
}
