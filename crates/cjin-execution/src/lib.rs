mod begin;
mod cache_parent;
mod check;
mod changed_first;
mod changes;
mod command;
mod counts;
mod directory;
mod ended_kind;
mod execute;
mod file_identity;
mod interpreter_note;
mod interpreters;
mod into_error;
mod kept_listing;
mod late_start;
#[cfg(test)]
#[path = "late_start_tests.rs"]
mod late_start_tests;
mod missing_file;
mod missing_test;
mod named_by_events;
mod no_temp_folder;
#[cfg(test)]
mod no_temp_folder_tests;
mod own_write;
mod own_write_unchanged;
mod rank_change;
#[cfg(test)]
mod rank_change_tests;
mod read_stat;
mod read_written;
mod record_with;
mod record_written;
mod refuse_launch;
mod refused;
mod rewrites;
mod same_bytes;
mod scan_error;
mod settle_wait;
mod settled_events;
mod stat;
mod stop;
mod stop_error;
#[cfg(test)]
mod stop_error_tests;
mod stop_message;
mod unfinished_fault;
mod verdict;
mod widest_cover;
mod written;
pub mod homebrew;
mod take_protected;
#[cfg(test)]
mod take_protected_tests;
pub use take_protected::take_protected;
use cjin_cases::JinConfig;
use cjin_rows::RowSource;
use cjin_tracer::Tracer;
pub use begin::begin;
pub use command::Command;
pub use execute::execute;
pub use no_temp_folder::no_temp_folder;
pub use own_write::OwnWrite;
pub use own_write_unchanged::own_write_unchanged;
pub use rank_change::rank_change;
pub use refused::Refused;
pub use rewrites::Rewrites;
pub(crate) use same_bytes::same_bytes;
pub use read_written::read_written;
pub use record_written::record_written;
pub use stop::Stop;
pub use stop_message::stop_message;
pub use written::Written;
use std::collections::BTreeSet;
use std::path::Path;

pub struct TraceInputs<'a> {
    pub code: Option<i32>,
    pub stop: Option<Stop>,
    pub ended: Option<cjin_runner::StopKind>,
    pub named: &'a std::collections::BTreeMap<String, BTreeSet<std::path::PathBuf>>,
    pub processes: &'a std::collections::BTreeMap<u32, cjin_tracer::Process>,
    pub created: &'a BTreeSet<std::path::PathBuf>,
    pub writes: &'a BTreeSet<std::path::PathBuf>,
    pub reads: &'a mut BTreeSet<std::path::PathBuf>,
    pub kinds: &'a mut std::collections::BTreeMap<std::path::PathBuf, &'static str>,
    pub rows: &'a mut Vec<cjin_rows::Row>,
    pub built: &'a mut Vec<cjin_rows::Row>,
    pub programs: &'a mut std::collections::BTreeMap<std::path::PathBuf, String>,
    pub changed: &'a mut Option<String>,
    pub refusal: &'a mut Option<String>,
    pub inputs_not_known: &'a mut Vec<String>,
    pub shared: &'a mut BTreeSet<std::path::PathBuf>,
}

/// Resources borrowed by a runner during a proof. Events return the changed paths and whether any were lost.
#[derive(Clone, Copy)]
pub struct Execution<'a> {
    pub config: &'a JinConfig,
    pub tracked: &'a BTreeSet<String>,
    pub evaluator: &'a (dyn RowSource + Sync),
    pub state: &'a Path,
    pub tracer: &'a (dyn Tracer + Sync),
    pub tools: Option<&'a Path>,
    pub events: Option<&'a (dyn Fn(std::time::SystemTime) -> (BTreeSet<String>, bool) + Sync)>,
}

impl Execution<'_> {
    /// Register accepted utilities for both discovery and execution. Keep other diagnoses intact.
    pub fn register_utilities(&self, run: &mut cjin_tracer::Traced, rows: &mut Vec<cjin_rows::Row>) {
        run.unseen.retain(|entry| {
            let Some(path) = cjin_tracer::accepted_unseen(entry) else { return true };
            if !self.evaluator.private(Path::new(path)) && !self.evaluator.is_output(Path::new(path), &run.created, self.tracked) {
                rows.push(self.evaluator.now(cjin_rows::OUT, path));
            }
            false
        });
    }

    /// A program row describes the original that supplied the image. Reopening its path
    /// here could register a replacement instead. Keep the verified hash even for a probe.
    pub fn read_rows(&self, run: &cjin_tracer::Traced) -> cjin_rows::ReadRows {
        let mut read = self.evaluator.rows_from_reads(&run.reads, &run.kinds, self.tracked, &run.created);
        for (path, hash) in &run.programs {
            if self.evaluator.is_output(path, &run.created, self.tracked) {
                continue;
            }
            read.rows.push(cjin_rows::Row::new(cjin_rows::PROGRAM, path.to_string_lossy(), format!("{hash}+x")));
        }
        read
    }
}
