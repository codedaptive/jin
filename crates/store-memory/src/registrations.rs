use super::newest::newest;
use super::*;
use std::collections::BTreeSet;

impl RegistrationIndex for Memory {
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        self.access("latest_keys", true, |state| {
            Ok(newest(state, Some(tests)).into_iter().map(|(test, (answer, _))| (test, answer)).collect())
        })
    }
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        self.access("registrations_of", true, |state| Self::registrations_where(state, Some(tests)))
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.access("rows_of", true, |state| Ok(state.rows.get(&(test.into(), key.into())).map(|rows| rows.to_vec()).unwrap_or_default()))
    }
}
impl Paths for Memory {
    fn groups_of(&self, wanted: &[Key]) -> Result<HashMap<Key, Vec<Row>>, String> {
        self.access("groups_of", true, |state| Ok(wanted.iter().filter_map(|key| state.groups.get(key).map(|rows| (key.clone(), rows.clone()))).collect()))
    }
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<Key>, String> {
        self.access("tests_for_paths", true, |state| Self::readers_of(state, cjin_rows::WT, name, hash, false))
    }
    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<Key>, String> {
        self.access("readers", true, |state| Self::readers_of(state, kind, name, None, kind != cjin_rows::OUT))
    }
    fn built_from(&self, kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<Key>, String> {
        self.access("built_from", true, |state| Self::readers_of(state, kind, name, hash, false))
    }
}

impl Memory {
    fn readers_of(state: &State, kind: &str, name: &str, hash: Option<&str>, observed: bool) -> Result<BTreeSet<Key>, String> {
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
    fn registrations_where(state: &State, tests: Option<&[String]>) -> Result<Registrations, String> {
        let mut out = Registrations::default();
        for (test, (answer, duration)) in newest(state, tests) {
            if let Some(ms) = duration {
                out.duration_ms.insert(test.clone(), ms);
            }
            out.latest_key.insert(test, answer);
        }
        for (id, rows) in selected(&state.rows, tests) {
            let (test, key) = id;
            if out.latest_key.contains_key(test) && !state.lost.contains(id) {
                out.by_test.entry(test.clone()).or_default().insert(key.clone(), rows.clone());
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "registrations_tests.rs"]
mod tests;
