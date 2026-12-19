use std::collections::BTreeMap;
use std::sync::Mutex;

pub(crate) static HELD: Mutex<BTreeMap<String, Vec<procio::Holder>>> = Mutex::new(BTreeMap::new());

pub fn held_open(program: &str) {
    crate::held_open_by(program, &[]);
}
