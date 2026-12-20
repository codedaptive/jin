mod cache_dir;
mod reserved;
mod reserved_names;
mod built_sources;
mod compile_filled;
mod stale_sources;
#[cfg(test)]
mod sources_fixture;
mod fill_empty;
mod hold_target;
mod origin_read;
mod origin_write;
mod skip;
mod target_env;
mod fill_target;
mod key;
mod origin;
mod sources;
mod recorded;
mod place_cache;
mod end_call;
mod rebase_dep_info;
mod rebuild_bin_exe_users;
mod started_line;
mod with_base;
mod absent_untracked;
mod artifacts;
mod recopied_by_cargo;
#[cfg(test)]
mod recopied_by_cargo_tests;
mod forget_rebuilt;
mod call_store;
mod kept_reads;
mod file;
mod bytes_of;
#[cfg(test)]
mod with_file_bytes;
mod mark_absent_members;
mod source;
mod stored_file;
#[cfg(test)]
#[path = "stored_file_tests.rs"]
mod stored_file_tests;
mod stored_module;
#[cfg(test)]
#[path = "stored_module_tests.rs"]
mod stored_module_tests;
mod discard;
#[cfg(unix)]
mod still_locked;
mod making;
mod sweep_work;
mod target_lock;
mod work_folder;
#[cfg(test)]
mod work_folder_tests;
mod workspace_key;
mod harness;
mod missing_harness;
mod build_files;
mod combined;
#[cfg(test)]
mod combined_tests;
mod held_readers_of;
#[cfg(test)]
mod held_readers_of_tests;
mod build_output;
mod snapshot;
mod candidates;
mod producer_error;
mod products;
mod build_script_runs;
mod rebuild;
mod trace_build;
#[cfg(test)]
mod trace_build_tests;
mod provenance;
mod unit_trace;
mod unit_record;
#[cfg(test)]
mod unit_record_tests;
mod owner;
mod unit_reads;
mod kept_build_reads;
mod units_untracked;
mod root_untracked;
mod listing_untracked;
mod root_untracked_reachable;
#[cfg(test)]
mod root_untracked_reachable_tests;
mod untracked_rows;
mod compilation;
mod compiled_inputs;
mod selection;
mod prepare;
mod program_owner;
mod owner_home;
mod home;
mod home_of;
mod prebuild_roots;
mod build_programs;
mod mark_outside;
mod inputs_not_known;
mod owner_notes;
mod record_outside;
mod rebuild_once;
mod kept_edited;
mod kept_failures;
mod place;
mod choose;
mod ask_ting;
mod place_names;
mod bare_blob;
#[cfg(test)]
mod bare_blob_tests;
mod holder;
mod kept_places;
mod builds_from;
mod built_from_unit;
mod keep_built_from;
mod rows_current;
mod harness_graph;
mod build_cargo;
mod build_with_dep_info;
mod clean_packages;
mod dep_info_gone;
mod cargo_build;
mod cargo_graph;
mod bounded_text;
#[cfg(test)]
mod bounded_text_tests;
mod cargo_list;
mod binary_listings;
#[cfg(test)]
mod binary_listings_tests;
mod target_src;
#[cfg(test)]
mod target_src_tests;
mod listing_names;
#[cfg(test)]
mod listing_names_tests;
mod build_once;
#[cfg(test)]
mod build_once_tests;
mod build_traced;
mod doc_build;
mod doc_env;
#[cfg(test)]
mod doc_env_tests;
mod doctest;
mod library;
mod libtest_args;
mod libtest_run;
mod libtest_runs;
mod measured;
mod plan_runs;
mod run_part;
mod links;
mod root_reads;
mod pinned_elsewhere;
mod rows_from_dep_info;
mod no_wrappers;
#[cfg(test)]
mod no_wrappers_tests;
mod run_cargo;
mod run_command;
mod wrappers;
mod runner_for_cargo;
mod run_bin;
mod sweep_bin;
mod validated_copy;
mod workspace_meta;
mod lock_stale;
mod lock_tracked;
mod locked;
mod metadata_args;
mod metadata_of;
mod workspace;
mod workspace_packages;
mod off_by_default;
mod is_gone;
mod package_targets;
mod cargo_test_runs;
mod package_of;
mod package_spec;
mod packages;
mod roots;
pub use packages::packages;
pub use roots::package_roots;
use build_cargo::{build_cargo, cargo};
use cargo_build::CargoBuild;
use cjin_cases::{TestCase, TestKind};
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{Row, WT};
use cjin_runner::{RunError, TestRun};
use rows_from_dep_info::rows_from_dep_info;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use validated_copy::{toolchain_env, validated_copy};
use doc_build::DocBuild;
type DocBuilds = HashMap<String, (String, Result<DocBuild, String>)>;
pub struct Cargo<'a> {
    doc_builds: Mutex<DocBuilds>,
    ctx: Execution<'a>,
    reads: Option<&'a (dyn cjin_store::BuildReads + Sync)>,
    store: call_store::CallStore,
    outputs: Mutex<artifacts::Artifacts>,
    run_bin: Mutex<Option<(PathBuf, cjin_runner::HeldLock)>>,
    epoch: std::sync::atomic::AtomicU64,
    parallel: std::sync::atomic::AtomicBool,
    access: std::sync::RwLock<()>,
    rebuilt: Mutex<BTreeSet<String>>,
    outside: Mutex<BTreeMap<String, BTreeMap<String, BTreeSet<String>>>>,
    builds: Mutex<HashMap<String, Result<CargoBuild, String>>>,
    metadata: Mutex<HashMap<PathBuf, Arc<serde_json::Value>>>,
    listing_only: bool,
    ting: Option<&'a (dyn cjin_ting::Ting + Sync)>,
    ting_failed: std::sync::OnceLock<cjin_ting::TingError>,
    placed: Mutex<HashMap<String, String>>,
    held: Mutex<HashMap<String, String>>,
    modules: Mutex<BTreeSet<String>>,
    held_modules: Mutex<HashMap<String, bool>>,
    file_bytes: Option<&'a (dyn Fn(&str) -> Option<Vec<u8>> + Sync)>,
    slot: Mutex<HashMap<PathBuf, PathBuf>>,
    pending: Mutex<HashMap<PathBuf, origin::Origin>>,
    base: Option<String>,
    started: Mutex<bool>,
    notes: Mutex<BTreeSet<String>>,
    protected: Mutex<BTreeSet<String>>,
    compiled: Mutex<HashMap<String, compiled_inputs::Compiled>>,
    places_loaded: Mutex<BTreeSet<String>>,
}
impl<'a> Cargo<'a> {
    pub fn new(ctx: Execution<'a>) -> Self {
        Self { ctx, outside: Mutex::default(), doc_builds: Mutex::default(), base: None, started: Mutex::new(false), epoch: Default::default(), parallel: Default::default(), access: Default::default(), reads: None, store: Default::default(), outputs: Mutex::default(), run_bin: Mutex::default(), builds: Mutex::default(), rebuilt: Mutex::default(), metadata: Mutex::default(), listing_only: false, ting: None, ting_failed: Default::default(), placed: Mutex::default(), held: Mutex::default(), modules: Mutex::default(), held_modules: Mutex::default(), file_bytes: None, slot: Mutex::default(), pending: Mutex::default(), notes: Mutex::default(), protected: Mutex::default(), compiled: Mutex::default(), places_loaded: Mutex::default() }
    }
    /// Use the repository's compilation evidence for harnesses and products alike.
    pub fn with_build_reads(mut self, reads: &'a (dyn cjin_store::BuildReads + Sync)) -> Self {
        self.reads = Some(reads);
        self
    }
    pub fn protected(&self) -> Vec<String> {
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }
    pub fn notes(&self) -> Vec<String> {
        let mut notes: Vec<_> = self.notes.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect();
        notes.extend(self.owner_notes());
        notes.extend(cjin_runner::take_held_open_line());
        notes
    }
    /// Asks `ting` where each listed test is declared (ruling 58), many tests to a question (ruling 70).
    pub fn with_ting(mut self, ting: &'a (dyn cjin_ting::Ting + Sync)) -> Self {
        self.ting = Some(ting);
        self
    }
    /// Builds only what listing the tests needs (ruling 70): the test targets, and the library and programs on their
    /// own, which tell a test module of any name (ruling 77), untraced, with no example and no doctest; a doctest is
    /// never listed. For `cjin init`, which runs nothing.
    pub fn listing_only(mut self) -> Self {
        self.listing_only = true;
        self.reads = None;
        self
    }
}
/// The rows every cargo test of `root` shares: its manifest, the workspace manifest and cargo's configuration. The
/// lock file, the toolchain pin, rustc's version, the compiler variables and the platform are not among them: a new
/// compiler or package makes no result stale.
fn build_level_rows(ctx: &Execution<'_>, root: &str) -> Vec<Row> {
    [cjin_cases::path_join(root, "Cargo.toml"), "Cargo.toml".into(), ".cargo/config.toml".into(), ".cargo/config".into()]
        .iter()
        .map(|f| ctx.evaluator.now(WT, f))
        .collect()
}
