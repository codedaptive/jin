use std::collections::BTreeSet;
use std::sync::Mutex;

pub(crate) static HELD: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

pub fn held_open(program: &str) {
    HELD.lock().unwrap_or_else(|e| e.into_inner()).insert(program.to_owned());
}
