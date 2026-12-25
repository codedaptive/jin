use std::sync::Mutex;

pub(crate) static REMOVALS: Mutex<Vec<String>> = Mutex::new(Vec::new());
