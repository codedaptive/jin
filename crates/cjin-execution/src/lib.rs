mod begin;
mod check;
mod changes;
mod command;
mod compiler_tool;
mod execute;
mod into_error;
mod refused;
mod stop;
mod verdict;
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
pub use refused::Refused;
pub use stop::Stop;
use std::collections::BTreeSet;
use std::path::Path;

/// Runner-specific observations can refine listings and add finder probes. Shared paths are
/// stored together after the normal read, untracked-file and edit checks.
pub struct TraceInputs<'a> {
    pub code: Option<i32>,
    /// Why the run was stopped before it ended, when it was and its runner reads the tests that finished.
    pub stop: Option<Stop>,
    pub named: &'a std::collections::BTreeMap<String, BTreeSet<std::path::PathBuf>>,
    pub processes: &'a std::collections::BTreeMap<u32, cjin_tracer::Process>,
    pub created: &'a BTreeSet<std::path::PathBuf>,
    pub writes: &'a BTreeSet<std::path::PathBuf>,
    pub reads: &'a mut BTreeSet<std::path::PathBuf>,
    pub kinds: &'a mut std::collections::BTreeMap<std::path::PathBuf, &'static str>,
    /// Replace derived files and signed program rows with their producer's inputs.
    pub rows: &'a mut Vec<cjin_rows::Row>,
    /// What a program the test started was built from: kept with what the test is built from, never as a read.
    pub built: &'a mut Vec<cjin_rows::Row>,
    pub programs: &'a mut std::collections::BTreeMap<std::path::PathBuf, String>,
    /// A changed build output holds this test until its inputs change.
    pub changed: &'a mut Option<String>,
    pub refusal: &'a mut Option<String>,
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

/// A tracer that cannot start makes every source unsafe to run.
pub fn startup_error(unit: &str, unseen: &[String]) -> Option<String> {
    unseen.iter().any(|e| e.ends_with(" (TracerCannotStart)") || e.ends_with(" (TraceForbidden)"))
        .then(|| format!("4:{unit}: the tracer could not start for {}. Check tracing permissions.", unseen.join(", ")))
}

/// An untracked input prevents both discovery and test recording (detail §5.2).
pub fn untracked_read(unit: &str, file: &str) -> String {
    format!("{unit} reads {file}, which git does not track. Track it, or declare it as outside in jin.toml.")
}

/// Whether a file can be launched as a program on this platform.
pub fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        path.is_file() && path.extension().and_then(|e| e.to_str())
            .is_some_and(|ext| ["exe", "com", "cmd", "bat"].iter().any(|e| ext.eq_ignore_ascii_case(e)))
    }
}
