mod apply_builds;
#[cfg(test)] mod apply_builds_tests;
mod build_reads;
mod add_run;
mod age_findings;
mod with_build;
mod access;
mod access_holding;
mod call_written;
mod clear_unknown_commit;
mod now;
mod pass_time;
mod reopen;
mod settle;
mod state;
mod access_after_stop;
#[cfg(test)] mod access_after_stop_tests;
mod access_pruning;
#[cfg(test)] mod access_pruning_tests;
mod execute;
#[cfg(test)] mod execute_tests;
mod lock_paced;
#[cfg(test)] mod lock_paced_tests;
mod damage;
mod delete_receipts;
mod forget_keys;
mod lose;
mod group_keys;
mod history;
mod inventories;
mod insert_inventory;
mod live_ids;
mod key_time;
use key_time::key_time;
mod newest;
mod newest_receipt;
mod observations;
#[cfg(test)] mod observations_tests;
mod observations_where;
mod open_as;
mod prune;
mod prune_all;
mod prune_listings;
mod prune_receipts;
mod read_caller_env;
mod read_config_digest;
mod receipt_by_id;
mod receipts;
mod remove_runs;
mod remove_standing_on;
mod run_by_id;
mod run_settlement;
mod save_into;
mod save_replacing_into;
mod save_invocation;
mod save_receipt_entry;
mod save_receipt_state;
mod registrations;
mod replaced;
mod selected;
mod set_aside;
mod sweep;
#[cfg(test)] mod sweep_tests;
mod sweep_builds;
#[cfg(test)] mod sweep_builds_tests;
mod sweep_history;
#[cfg(test)] mod sweep_history_tests;
mod tie_latest_runs;
#[cfg(test)] mod tie_latest_runs_tests;
mod unsettled;
mod version;
mod deadline;
mod with_deadline;
mod with_first_commit;
mod with_kinds;
#[cfg(test)] mod with_kinds_tests;
mod with_set_aside;
#[cfg(test)] mod with_set_aside_tests;
mod push_findings;
use cjin_rows::Row;
use cjin_store::*;
pub use damage::Damage;
use push_findings::push_findings;
use selected::selected;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{atomic::{AtomicBool, AtomicU64}, Arc, Mutex};
use state::State;
type Key = (String, String);
type Run = (Observation, bool, String, Option<((String, String), i64)>, i64);
type CallOrder = (i64, u32, i64);
#[derive(Clone)]
pub struct Memory(
    Arc<Mutex<State>>, Deadline, Arc<Latch>, Arc<AtomicBool>, Option<SetAside>,
    Arc<Mutex<CallState>>, Arc<AtomicU64>, Option<String>, Arc<RunnerKinds>, Arc<Mutex<PendingRuns>>,
);

impl Default for Memory {
    fn default() -> Self {
        Self(
            Default::default(), Deadline::new(Deadline::DEFAULT), Default::default(), Default::default(),
            None, Default::default(), Default::default(), None, Default::default(), Default::default(),
        )
    }
}
