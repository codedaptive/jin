use super::newest::newest;
use super::*;
use cjin_store::LatestDuration;
use std::collections::BTreeSet;

impl RegistrationIndex for Memory {
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        self.access("latest_keys", true, |state| {
            Ok(newest(state, Some(tests)).into_iter().map(|(test, (answer, _))| (test, answer)).collect())
        })
    }
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        self.access("registrations_of", true, |state| Ok(Self::registrations_where(state, Some(tests))))
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.access("rows_of", true, |state| Ok(state.rows.get(&(test.into(), key.into())).map(|rows| rows.to_vec()).unwrap_or_default()))
    }
    fn file_times_of(&self, files: &[(String, String)]) -> Result<HashMap<(String, String), i64>, String> {
        self.access("file_times_of", true, |state| {
            Ok(files.iter().filter_map(|key| state.file_times.get(key).map(|ms| (key.clone(), *ms))).collect())
        })
    }
}
impl Paths for Memory {
    fn groups_of(&self, wanted: &[Key]) -> Result<HashMap<Key, Vec<Row>>, String> {
        self.access("groups_of", true, |state| {
            Ok(wanted.iter().filter(|key| cjin_rows::old_startup_runner(&key.0).is_none())
                .filter_map(|key| state.groups.get(key).map(|rows| (key.clone(), rows.clone()))).collect())
        })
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
        if kind == cjin_rows::GROUP && cjin_rows::old_startup_runner(name).is_some() {
            return Ok(BTreeSet::new());
        }
        let matches = |r: &Row| r.kind == kind && r.name == name && hash.is_none_or(|h| h == r.hash);
        let reads = |r: &Row| {
            matches(r)
                || r.kind == cjin_rows::GROUP && cjin_rows::old_startup_runner(&r.name).is_none()
                    && !(observed && cjin_rows::is_build_group(r))
                    && state.groups.get(&(r.name.clone(), r.hash.clone())).is_some_and(|g| g.iter().any(matches))
        };
        Ok(state.rows.iter().filter(|(_, rows)| rows.iter().any(reads)).map(|(k, _)| k.clone()).collect())
    }
}

impl Memory {
    pub(super) fn registrations_where(state: &State, tests: Option<&[String]>) -> Registrations {
        let mut out = Registrations::default();
        for (test, (answer, duration)) in newest(state, tests) {
            out.duration_ms.extend(answered(duration).map(|ms| (test.clone(), ms)));
            out.latest_key.insert(test, answer);
        }
        let mut records: HashMap<&String, Vec<_>> = HashMap::new();
        for (id, _) in selected(&state.index, tests) {
            let time = key_time(state, id);
            let reason = state.lost.contains(id).then(|| {
                out.unreadable_inputs.entry(id.0.clone()).or_default().insert(id.1.clone());
                UNREADABLE_INPUTS.to_string()
            });
            if time.is_some() || reason.is_some() {
                records.entry(&id.0).or_default().push((id.1.clone(), time, reason));
            }
        }
        for (test, records) in records {
            let missing = missing_keys(records);
            if !missing.is_empty() {
                out.missing.insert(test.clone(), missing);
            }
        }
        for (id, rows) in selected(&state.rows, tests) {
            let (test, key) = id;
            let missing = out.missing.get(test).is_some_and(|keys| keys.contains_key(key));
            if out.latest_key.contains_key(test) && !missing {
                out.by_test.entry(test.clone()).or_default().insert(key.clone(), rows.clone());
            }
        }
        out
    }
}

fn answered(duration: LatestDuration) -> Option<Option<i64>> {
    match duration {
        LatestDuration::Measured(ms) => Some(Some(ms)),
        LatestDuration::Unmeasured => Some(None),
        LatestDuration::Tied => None,
    }
}

#[cfg(test)]
#[path = "registrations_tests.rs"]
mod tests;
