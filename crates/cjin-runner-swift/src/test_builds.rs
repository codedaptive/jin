use crate::Record;
use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::{Mutex, Once}};

#[path = "cache.rs"]
mod cache;
#[path = "started.rs"]
mod started;
#[path = "hold.rs"]
mod hold;
#[path = "prune.rs"]
mod prune;
#[path = "place.rs"]
mod place;
#[path = "cached_build.rs"]
mod cached_build;
#[path = "fill.rs"]
mod fill;
#[path = "end_call.rs"]
mod end_call;

struct Slot {
    path: PathBuf,
    _lock: cjin_runner::HeldLock,
    started: String,
    origin: Option<Record>,
    pending: Option<Record>,
}

pub struct TestBuilds {
    state: PathBuf,
    top: PathBuf,
    base: Option<String>,
    slots: Mutex<BTreeMap<String, Slot>>,
    sweep: Once,
}

impl TestBuilds {
    pub fn new(state: &Path, top: &Path, base: Option<String>) -> Self {
        Self {
            state: state.join("swift"), top: top.into(), base,
            slots: Mutex::default(), sweep: Once::new(),
        }
    }
}
