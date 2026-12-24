use std::collections::BTreeMap;
use std::time::SystemTime;

pub struct BeforeRun {
    taken: SystemTime,
    hashes: BTreeMap<String, String>,
}

#[path = "before_run_new.rs"]
mod before_run_new;
#[path = "before_run_recorded.rs"]
mod before_run_recorded;
