use crate::Record;
use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::{Mutex, OnceLock}};

#[path = "cache.rs"]
mod cache;
#[path = "started.rs"]
mod started;
#[path = "hold.rs"]
mod hold;
#[path = "linked.rs"]
mod linked;
#[path = "prune.rs"]
mod prune;
#[path = "remove.rs"]
mod remove;
#[path = "pend.rs"]
mod pend;
#[path = "unpend.rs"]
mod unpend;
#[path = "place.rs"]
mod place;
#[path = "place_pending.rs"]
mod place_pending;
#[path = "cached_build.rs"]
mod cached_build;
#[path = "fill.rs"]
mod fill;

struct Slot {
    path: PathBuf,
    _folder: cjin_runner::RunFolder,
    started: String,
    origin: Option<Record>,
    pending: Option<Record>,
}

pub struct TestBuilds {
    state: PathBuf,
    top: PathBuf,
    commit: Option<String>,
    slots: Mutex<BTreeMap<String, Slot>>,
    pub(crate) fallback: OnceLock<String>,
    pub(crate) bound_faults: cjin_runner::BoundFaults,
}

impl TestBuilds {
    pub fn new(state: &Path, top: &Path, commit: Option<String>) -> Self {
        Self {
            state: state.join("swift"), top: top.into(), commit,
            slots: Mutex::default(), fallback: OnceLock::new(), bound_faults: cjin_runner::BoundFaults::default(),
        }
    }
}
