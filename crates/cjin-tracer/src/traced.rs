use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::{NoTempFolder, Process, StartFault, Unfinished};

#[derive(Default, Clone)]
pub struct Traced {
    pub named: BTreeMap<String, BTreeSet<PathBuf>>,
    pub signal: Option<i32>,
    pub code: Option<i32>,
    pub processes: BTreeMap<u32, Process>,
    pub why: String,
    pub told: bool,
    pub ended_by_jin: bool,
    pub refused: bool,
    pub not_installed: bool,
    pub fault: Option<StartFault>,
    pub no_temp_folder: Option<NoTempFolder>,
    pub unfinished: Option<Unfinished>,
    pub over_limit: Option<Instant>,
    pub output: String,
    pub wall: Duration,
    pub seen: Option<Instant>,
    pub created: BTreeSet<PathBuf>,
    pub writes: BTreeSet<PathBuf>,
    pub reads: BTreeSet<PathBuf>,
    pub kinds: BTreeMap<PathBuf, &'static str>,
    pub unresolved: BTreeSet<PathBuf>,
    pub removed: BTreeSet<PathBuf>,
    pub renamed: BTreeMap<PathBuf, PathBuf>,
    pub unresolved_created: BTreeSet<PathBuf>,
    pub unresolved_removed: BTreeSet<PathBuf>,
    pub unresolved_rename_from: BTreeSet<PathBuf>,
    pub unresolved_rename_to: BTreeSet<PathBuf>,
    pub programs: BTreeMap<PathBuf, String>,
    pub unseen: Vec<String>,
}
