mod cache_dir;
mod reserved;
mod fill_empty;
mod hold_target;
mod origin_read;
mod origin_write;
mod skip;
mod target_env;
mod fill_target;
mod bookkeeping;
mod manifest_root;
mod cargo_path;
use cargo_path::cargo_path;
mod canonical_write;
mod path_missing;
use path_missing::path_missing;
mod key;
mod origin;
mod own_lock_rows;
mod pend_cache;
mod unpend_cache;
mod place_cache;
mod place_copy;
mod place_pending;
mod rebase_dep_info;
mod started_line;
mod with_base;
mod with_left_out;
mod with_watch_mode;
mod append_builds;
mod attach_build_records;
mod take_prebuilt;
mod build_batch;
mod build_for;
mod for_owner;
use build_for::BuildFor;
mod claim_listing_builds;
mod listing_records;
mod deferred;
mod absent_untracked;
mod untracked_state;
mod member_state;
mod unreadable_read;
mod artifacts;
#[cfg(test)]
#[path = "artifacts_tests.rs"]
mod artifacts_tests;
mod forget_rebuilt;
mod call_store;
mod case_reads;
#[cfg(test)]
#[path = "case_reads_tests.rs"]
mod case_reads_tests;
mod read_only;
mod is_read_only;
mod file;
mod before_rows;
mod collected_listing;
mod settle_listing;
mod failed_listing_build;
mod listing_lock_evidence;
mod traced_failure;
mod untracked_failure;
mod changed_pending;
mod failed_reads;
mod made_since;
#[cfg(test)]
#[path = "made_since_tests.rs"]
mod made_since_tests;
mod mark_absent_members;
mod source;
mod stored_file;
#[cfg(test)]
#[path = "stored_file_tests.rs"]
mod stored_file_tests;
mod kept_file;
#[cfg(test)]
#[path = "kept_file_tests.rs"]
mod kept_file_tests;
mod product_for_slot;
mod finish_builds;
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
mod pinned_row;
mod stored_current;
mod products;
mod closure;
mod closure_keys;
mod read_save;
mod build_saves;
mod save_units;
mod artifacts_written;
mod unit_writes;
mod rebuild;
mod trace_build;
mod check_build_stop;
mod fault_key;
mod carry_meta_fault;
mod unless_cut;
mod compile_args;
mod build_evidence;
#[cfg(test)]
mod build_evidence_tests;
#[cfg(test)]
mod evidence_fixture;
mod listing_build;
mod listing_events;
mod provenance;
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
#[cfg(test)]
mod compilation_tests;
mod compiled_inputs;
mod selection;
mod prepare;
mod program_owner;
mod owner_home;
mod home;
mod home_of;
mod left_out_member;
mod unlisted_member;
mod owner_meta;
mod prebuild_roots;
mod build_programs;
mod program_targets;
mod mark_outside;
mod rebuild_once;
mod kept_failures;
mod member_run;
mod nothing_to_keep;
mod learned_cases;
mod learned_group;
mod place;
mod choose;
mod ask_ting;
mod place_names;
mod kept_places;
mod kept_roles;
mod body_row;
mod listing_holds;
mod builds_from;
mod built_from_unit;
mod keep_built_from;
mod harness_graph;
mod build_cargo;
mod build_level_rows;
mod build_with_dep_info;
mod plan_fault;
#[cfg(test)]
mod plan_fault_tests;
mod config_chain;
#[cfg(test)]
mod config_chain_tests;
mod clean_packages;
mod dep_info;
mod dep_info_gone;
mod dep_info_gone_programs;
mod inputs_not_known;
mod untold_note;
mod cargo_build;
mod cargo_graph;
mod bounded_text;
#[cfg(test)]
mod bounded_text_tests;
mod cargo_list;
mod cargo_program;
#[cfg(test)]
mod cargo_program_tests;
mod binary_listings;
#[cfg(test)] mod binary_listings_tests;
mod target_src;
#[cfg(test)] mod target_src_tests;
mod source_target;
#[cfg(test)] mod source_target_tests;
mod uncollected_built_from;
mod listing_names;
#[cfg(test)] mod listing_names_tests;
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
mod list_doctests;
mod listing_fault;
#[cfg(test)] mod listing_fault_tests;
mod pinned_dirs;
mod dep_gap;
mod dep_gap_note;
mod dep_rows;
mod no_wrappers;
#[cfg(test)]
mod no_wrappers_tests;
mod route_rustc;
pub use route_rustc::route_rustc;
mod rustc_argv;
#[cfg(test)]
mod rustc_argv_tests;
mod run_cargo;
mod run_command;
mod wrappers;
mod runner_for_cargo;
mod toolchain_env;
#[cfg(test)]
mod toolchain_env_tests;
mod validated_copy;
mod workspace_fault;
mod workspace_run_fault;
#[cfg(test)] mod workspace_run_fault_tests;
mod workspace_meta;
mod workspace_of;
mod off_by_default;
mod package_of;
mod packages;
mod metadata_fault;
#[cfg(test)] mod metadata_fault_tests;
mod lock_absent;
mod needs_build;
#[cfg(test)]
mod needs_build_tests;
mod lock_stale;
mod versions;
mod lock_tracked;
mod locked;
mod protected;
mod roots;
pub use packages::packages;
pub use roots::package_roots;
use build_cargo::{build_cargo, cargo};
use build_level_rows::build_level_rows;
use cargo_build::CargoBuild;
use cjin_cases::{TestCase, TestKind};
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{Row, WT};
use cjin_runner::{RunError, TestRun};
use dep_info::dep_info;
use dep_rows::{dep_rows, DepRows};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;
use toolchain_env::toolchain_env;
use validated_copy::validated_copy;
pub struct Cargo<'a> {
    versions: Mutex<HashMap<String, versions::RootAnswers>>,
    ctx: Execution<'a>,
    reads: Option<&'a (dyn cjin_store::BuildReads + Sync)>,
    store: call_store::CallStore<'a>,
    listing_builds: Mutex<Vec<listing_build::ListingBuild>>,
    build_evidence: Mutex<build_evidence::BuildEvidence>,
    build_started: Mutex<HashMap<String, std::time::Instant>>,
    build_changes: Mutex<HashMap<String, (cjin_runner::StepFault, String)>>,
    failed_reads: Mutex<HashMap<String, failed_reads::FailedReads>>,
    untracked_failed: Mutex<BTreeSet<String>>,
    failed_lists: Mutex<BTreeSet<String>>,
    unread_builds: Mutex<BTreeSet<String>>,
    outputs: Mutex<artifacts::Artifacts>,
    parallel: std::sync::atomic::AtomicBool,
    access: std::sync::RwLock<()>,
    rebuilt: Mutex<BTreeSet<String>>,
    outside: Mutex<BTreeSet<String>>,
    builds: Mutex<HashMap<String, Result<CargoBuild, cjin_runner::StepFault>>>,
    workspaces: Mutex<HashMap<String, Result<PathBuf, cjin_runner::StepFault>>>,
    metadata: Mutex<HashMap<PathBuf, Arc<serde_json::Value>>>,
    listing_only: bool,
    left_out: BTreeSet<String>,
    ting: Option<&'a (dyn cjin_ting::Ting + Sync)>,
    ting_failed: std::sync::OnceLock<cjin_ting::TingError>,
    placed: Mutex<HashMap<String, String>>,
    modules: Mutex<BTreeSet<String>>,
    slot: Mutex<HashMap<PathBuf, cjin_runner::RunFolder>>,
    staging: std::sync::OnceLock<Result<cjin_runner::RunFolder, String>>,
    product_target: Mutex<HashMap<PathBuf, PathBuf>>,
    commit: Option<String>,
    started: Mutex<bool>,
    notes: Mutex<BTreeSet<String>>,
    protected: Mutex<BTreeSet<String>>,
    compiled: Mutex<HashMap<String, compiled_inputs::Compiled>>,
    places_loaded: Mutex<BTreeSet<String>>,
    host: Mutex<Option<String>>,
    made: Mutex<BTreeMap<PathBuf, (SystemTime, cjin_execution::Written)>>,
    pending: Mutex<BTreeSet<(PathBuf, PathBuf)>>,
    own_locks: Mutex<BTreeMap<String, cjin_execution::OwnWrite>>,
    bound_faults: cjin_runner::BoundFaults,
}
impl<'a> Cargo<'a> {
    pub fn new(ctx: Execution<'a>) -> Self {
        Self { ctx, build_evidence: Mutex::default(), build_started: Mutex::default(), build_changes: Mutex::default(), failed_reads: Mutex::default(), untracked_failed: Mutex::default(), failed_lists: Mutex::default(), unread_builds: Mutex::default(), listing_builds: Mutex::default(), outside: Mutex::default(), commit: None, started: Mutex::new(false), parallel: Default::default(), access: Default::default(), reads: None, store: call_store::CallStore::new(ctx.permit), outputs: Mutex::default(), builds: Mutex::default(), rebuilt: Mutex::default(), workspaces: Mutex::default(), metadata: Mutex::default(), listing_only: false, ting: None, left_out: BTreeSet::new(), ting_failed: Default::default(), placed: Mutex::default(), modules: Mutex::default(), slot: Mutex::default(), staging: Default::default(), product_target: Mutex::default(), notes: Mutex::default(), protected: Mutex::default(), compiled: Mutex::default(), places_loaded: Mutex::default(), host: Mutex::default(), made: Mutex::default(), pending: Mutex::default(), own_locks: Mutex::default(), bound_faults: Default::default(), versions: Mutex::default() }
    }
    /// Use the repository's compilation evidence for harnesses and products alike.
    pub fn with_build_reads(mut self, reads: &'a (dyn cjin_store::BuildReads + Sync)) -> Self {
        self.reads = Some(reads);
        self
    }
    pub fn notes(&self) -> Vec<String> {
        let mut notes: Vec<_> = self.notes.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect();
        notes.extend(cjin_runner::take_held_open_line());
        notes.extend(cjin_runner::take_removal_lines());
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
