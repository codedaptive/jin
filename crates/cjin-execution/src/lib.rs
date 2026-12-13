//! Run a prepared test and decide whether its result can be recorded.
mod execute;
use cjin_cases::JinConfig;
use cjin_rows::RowSource;
use cjin_tracer::Tracer;
pub use execute::{begin, execute, Command};
use std::collections::BTreeSet;
use std::path::Path;

/// Resources borrowed by a runner during a proof. Events return the changed paths and whether any were lost.
#[derive(Clone, Copy)]
pub struct Execution<'a> {
    pub config: &'a JinConfig,
    pub tracked: &'a BTreeSet<String>,
    pub evaluator: &'a dyn RowSource,
    pub state: &'a Path,
    pub tracer: &'a dyn Tracer,
    pub tools: Option<&'a Path>,
    pub events: Option<&'a dyn Fn() -> (BTreeSet<String>, bool)>,
}

/// An untracked input prevents both discovery and test recording (detail §5.2).
pub fn untracked_read(unit: &str, file: &str) -> String {
    format!("{unit} reads {file}, which git does not track. Track it, or declare it as outside in jin.toml.")
}
