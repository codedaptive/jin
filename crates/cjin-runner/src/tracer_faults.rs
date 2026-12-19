use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

#[derive(Default)]
pub struct TracerFaults(Mutex<BTreeMap<String, BTreeSet<String>>>);

impl TracerFaults {
    pub fn record(&self, entry: &str, tests: impl IntoIterator<Item = impl Into<String>>) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).entry(entry.to_owned()).or_default()
            .extend(tests.into_iter().map(Into::into));
    }

    pub fn list(&self) -> Vec<(String, Vec<String>)> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).iter()
            .map(|(entry, ids)| (entry.clone(), ids.iter().cloned().collect())).collect()
    }
}

#[cfg(test)]
#[path = "tracer_faults_tests.rs"]
mod tests;
