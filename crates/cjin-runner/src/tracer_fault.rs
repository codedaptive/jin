use std::collections::BTreeSet;
use std::sync::Mutex;

pub(crate) static FAULTS: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

pub fn tracer_fault(entry: &str) {
    FAULTS.lock().unwrap_or_else(|e| e.into_inner()).insert(entry.to_owned());
}
