use super::*;
use std::collections::BTreeSet;

fn newest_keys<'a>(entries: impl Iterator<Item = (&'a Key, i64)>) -> impl Iterator<Item = &'a Key> {
    let mut latest = HashMap::new();
    for (id, time) in entries {
        match latest.get_mut(&id.0) {
            Some((t, best)) if time == *t => {
                if *best != Some(id) {
                    *best = None;
                }
            }
            Some((t, _)) if time < *t => {}
            _ => { latest.insert(&id.0, (time, Some(id))); }
        }
    }
    latest.into_values().filter_map(|(_, key)| key)
}

impl RegistrationIndex for Memory {
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        self.access("latest_keys", true, |state| {
            let entries = selected(&state.index, Some(tests)).map(|(id, &(_, time))| (id, time));
            Ok(newest_keys(entries).map(|(test, key)| (test.clone(), Newest::Usable(key.clone()))).collect())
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
        let entries = selected(&state.rows, tests).map(|(id, rows)| {
            let (test, key) = id;
            out.by_test.entry(test.clone()).or_default().insert(key.clone(), rows.clone());
            (id, state.index[id].1)
        });
        for id in newest_keys(entries) {
            out.latest_key.insert(id.0.clone(), Newest::Usable(id.1.clone()));
            out.duration_ms.insert(id.0.clone(), state.index[id].0);
        }
        out.by_test.retain(|test, _| out.latest_key.contains_key(test));
        Ok(out)
    }
}

#[cfg(test)]
#[path = "registrations_tests.rs"]
mod tests;
