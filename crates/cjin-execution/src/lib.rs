mod begin;
mod built_folders;
#[cfg(test)]
mod built_folders_tests;
mod check;
mod changes;
mod command;
mod execute;
mod into_error;
mod kept_rows;
mod missing_test;
mod refused;
mod stop;
mod verdict;
mod widest_cover;
pub mod homebrew;
mod take_protected;
#[cfg(test)]
mod take_protected_tests;
pub use take_protected::take_protected;
mod take_untraced;
#[cfg(test)]
mod take_untraced_tests;
pub use take_untraced::take_untraced;
pub use widest_cover::widest_cover;
use cjin_cases::JinConfig;
use cjin_rows::RowSource;
use cjin_tracer::Tracer;
pub use begin::begin;
pub use command::Command;
pub use execute::execute;
pub use refused::Refused;
pub use stop::Stop;
use std::collections::BTreeSet;
use std::path::Path;

pub struct TraceInputs<'a> {
    pub code: Option<i32>,
    pub stop: Option<Stop>,
    pub named: &'a std::collections::BTreeMap<String, BTreeSet<std::path::PathBuf>>,
    pub processes: &'a std::collections::BTreeMap<u32, cjin_tracer::Process>,
    pub unseen: &'a [String],
    pub created: &'a BTreeSet<std::path::PathBuf>,
    pub writes: &'a BTreeSet<std::path::PathBuf>,
    pub reads: &'a mut BTreeSet<std::path::PathBuf>,
    pub kinds: &'a mut std::collections::BTreeMap<std::path::PathBuf, &'static str>,
    pub rows: &'a mut Vec<cjin_rows::Row>,
    pub built: &'a mut Vec<cjin_rows::Row>,
    pub changed: &'a mut Option<String>,
    pub refusal: &'a mut Option<String>,
    pub inputs_not_known: &'a mut Vec<String>,
    pub shared: &'a mut BTreeSet<std::path::PathBuf>,
}

#[derive(Clone, Copy)]
pub struct Execution<'a> {
    pub config: &'a JinConfig,
    pub tracked: &'a BTreeSet<String>,
    pub evaluator: &'a (dyn RowSource + Sync),
    pub state: &'a Path,
    pub tracer: &'a (dyn Tracer + Sync),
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

    pub fn read_rows(&self, run: &cjin_tracer::Traced) -> cjin_rows::ReadRows {
        self.evaluator.rows_from_reads(&run.reads, &run.kinds, self.tracked, &run.created)
    }
}
