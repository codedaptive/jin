//! Run a prepared test and decide whether its result can be recorded.
mod check;
mod execute;
use cjin_cases::JinConfig;
use cjin_rows::RowSource;
use cjin_tracer::Tracer;
pub use execute::{begin, execute, Command};
use std::collections::BTreeSet;
use std::path::Path;

/// Runner-specific observations can refine listings and add finder probes. Shared paths are
/// stored together after the normal read, untracked-file and edit checks.
pub struct TraceInputs<'a> {
    pub reads: &'a mut BTreeSet<std::path::PathBuf>,
    pub kinds: &'a mut std::collections::BTreeMap<std::path::PathBuf, &'static str>,
    pub shared: &'a mut BTreeSet<std::path::PathBuf>,
}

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

impl Execution<'_> {
    /// A program row describes the original that supplied the image. Reopening its path
    /// here could register a replacement instead. Keep the verified hash even for a probe.
    pub fn read_rows(&self, run: &cjin_tracer::Traced) -> cjin_rows::ReadRows {
        let mut read = self.evaluator.rows_from_reads(&run.reads, &run.kinds, self.tracked);
        for (path, hash) in &run.programs {
            read.rows.push(cjin_rows::Row::new(cjin_rows::PROGRAM, path.to_string_lossy(), format!("{hash}+x")));
        }
        read
    }
}

/// An untracked input prevents both discovery and test recording (detail §5.2).
pub fn untracked_read(unit: &str, file: &str) -> String {
    format!("{unit} reads {file}, which git does not track. Track it, or declare it as outside in jin.toml.")
}
