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
#[path = "place.rs"]
mod place;
#[path = "cached_build.rs"]
mod cached_build;
#[path = "fill.rs"]
mod fill;

struct Slot {
    path: PathBuf,
    _folder: cjin_runner::RunFolder,
    started: String,
    origin: Option<Record>,
}

pub struct TestBuilds {
    state: PathBuf,
    top: PathBuf,
    base: Option<String>,
    slots: Mutex<BTreeMap<String, Slot>>,
    pub(crate) fallback: OnceLock<String>,
}

impl TestBuilds {
    pub fn new(state: &Path, top: &Path, base: Option<String>) -> Self {
        Self {
            state: state.join("swift"), top: top.into(), base,
            slots: Mutex::default(), fallback: OnceLock::new(),
        }
    }
}
