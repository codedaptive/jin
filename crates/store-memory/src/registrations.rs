//! Lookup by registration, group, and worktree path.
use super::*;
use std::collections::BTreeSet;
impl RegistrationIndex for Memory {
    fn all_registrations(&self) -> Result<Registrations, String> {
        let state = self.0.lock().unwrap();
        let mut out = Registrations::default();
        let mut latest = HashMap::new();
        for ((test, key), rows) in &state.rows {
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
    fn imports_for(&self, keys: &[(&str, &str)]) -> Result<ImportsByTest, String> {
        let state = self.0.lock().unwrap();
        let mut imports = ImportsByTest::new();
        for &(test, key) in keys {
            if let Some(edges) = state.imports.get(&(test.into(), key.into())) {
                imports.insert(test.to_owned(), edges.clone());
            }
        }
        Ok(imports)
    }
    fn registrations_index(&self) -> Result<HashMap<String, Vec<(String, i64, i64)>>, String> {
        let mut out: HashMap<_, Vec<_>> = HashMap::new();
        for ((test, key), (ms, time)) in &self.0.lock().unwrap().index {
            out.entry(test.clone()).or_default().push((key.clone(), *ms, *time));
        }
        for keys in out.values_mut() {
            keys.sort_by_key(|k| k.2);
        }
        Ok(out)
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        Ok(self.0.lock().unwrap().rows.get(&(test.into(), key.into())).cloned().unwrap_or_default())
    }
    fn changed_registrations(&self, current: &dyn Fn(&Row) -> String) -> Result<BTreeSet<Key>, String> {
        let state = self.0.lock().unwrap();
        let changed: BTreeSet<_> =
            state.rows.values().flatten().collect::<BTreeSet<_>>().into_iter().filter(|r| current(r) != r.hash).collect();
        Ok(state.rows.iter().filter(|(_, rows)| rows.iter().any(|r| changed.contains(r))).map(|(k, _)| k.clone()).collect())
    }
}
impl Paths for Memory {
    fn all_groups(&self) -> Result<HashMap<Key, Vec<Row>>, String> {
        Ok(self.0.lock().unwrap().groups.clone())
    }
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<Key>, String> {
        let state = self.0.lock().unwrap();
        let matches = |r: &Row| r.kind == cjin_rows::WT && r.name == name && hash.is_none_or(|h| h == r.hash);
        let reads = |r: &Row| {
            matches(r)
                || r.kind == cjin_rows::GROUP
                    && state.groups.get(&(r.name.clone(), r.hash.clone())).is_some_and(|g| g.iter().any(matches))
        };
        Ok(state.rows.iter().filter(|(_, rows)| rows.iter().any(reads)).map(|(k, _)| k.clone()).collect())
    }
}
