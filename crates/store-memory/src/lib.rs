mod build_reads;
mod age_findings;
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
mod live_ids;
mod newest;
mod newest_receipt;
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
mod remove_standing_on;
mod run_by_id;
mod save_into;
mod save_invocation;
mod save_receipt_entry;
mod save_receipt_state;
mod registrations;
mod replaced;
mod selected;
mod set_aside;
mod sweep;
mod sweep_builds;
#[cfg(test)] mod sweep_builds_tests;
mod sweep_history;
#[cfg(test)] mod sweep_history_tests;
mod unsettled;
mod version;
mod deadline;
mod with_deadline;
mod with_first_commit;
mod with_set_aside;
#[cfg(test)] mod with_set_aside_tests;
mod push_findings;
use cjin_rows::Row;
use cjin_store::*;
pub use damage::Damage;
use forget_keys::forget_keys;
use push_findings::push_findings;
use run_by_id::run_by_id;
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
    Arc<Mutex<CallState>>, Arc<AtomicU64>,
);

impl Default for Memory {
    fn default() -> Self {
        Self(
            Default::default(), Deadline::new(Deadline::DEFAULT), Default::default(), Default::default(),
            None, Default::default(), Default::default(),
        )
    }
}

impl Observations for Memory {
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.access_holding("save_runs", |state, own| Ok(save_into::save_into(state, runs, "", "", &[], own, self.now())))
    }
    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[Key],
    ) -> Result<Vec<String>, String> {
        self.access_holding("save_runs", |state, own| {
            Ok(save_into::save_into(state, runs, runner, root, tools, own, self.now()))
        })
    }
    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[Key],
        replaced: &[(String, Vec<String>)], kept: &[String],
    ) -> Result<Vec<String>, String> {
        self.access_holding("save_runs_replacing", |state, own| {
            let mut next = state.clone();
            for (test, keys) in replaced {
                for key in keys {
                    forget_keys(&mut next, test, std::slice::from_ref(key), &Forgetting::replacing(runs, test, key, kept));
                }
            }
            let saved = save_into::save_into(&mut next, runs, runner, root, tools, own, self.now());
            *state = next;
            Ok(saved)
        })
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.access("output_for", true, |state| Ok(run_by_id(state, id).map(|(_, run)| run.2.clone())))
    }
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        self.access("observation_of", true, |state| {
            let Some(((test, key), (obs, _, output, _, time))) = run_by_id(state, id) else { return Ok(None) };
            let Ok(outcome) = classify_outcome(obs.outcome.clone(), || Ok::<_, std::convert::Infallible>([output]));
            Ok(Some(StoredObservation { id: obs.id.clone(), test: test.clone(), key: key.clone(), time: *time, outcome }))
        })
    }
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<Key, Vec<Observation>>, String> {
        self.access("observations_of", true, |state| Self::observations_where(state, Some(tests)))
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.access("unsettled_among", true, |state| Ok(unsettled::unsettled(state, prefixes)))
    }
    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.access("forget_test", false, |state| {
            let mut next = state.clone();
            let forgotten = forget_keys(&mut next, test, keys, &Forgetting::all());
            if let Some(message) = because.filter(|_| forgotten > 0) {
                push_findings(&mut next, &[Finding::Event { kind: "forgotten", test, files: Vec::new(), message: message.into() }]);
            }
            *state = next;
            Ok(forgotten)
        })
    }
    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        self.access("forget_passes", false, |state| {
            Ok(tests.iter().map(|(test, keys)| forget_keys(state, test, keys, &Forgetting::passes())).sum())
        })
    }
}
