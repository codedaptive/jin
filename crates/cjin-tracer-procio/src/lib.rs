mod kept_names;
#[cfg(test)]
mod kept_names_tests;
mod kinds;
#[cfg(test)]
mod kinds_tests;
mod outcome_traced;
#[cfg(test)]
mod outcome_traced_tests;
mod procio_in;
mod start_fault;
#[cfg(test)]
mod start_fault_tests;
mod unfinished;
#[cfg(test)]
mod unfinished_tests;
mod stop_flags;
#[cfg(test)]
mod stop_flags_tests;
mod test_tmp;
#[cfg(test)]
mod test_tmp_tests;
mod trace_spec;
#[cfg(test)]
mod trace_spec_tests;
mod unseen_entry;
#[cfg(test)]
mod unseen_entry_tests;

pub use procio_in::ProcioIn;
pub use procio::request_stop;

use cjin_tracer::{Traced, Tracer};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

pub struct Procio;
impl Tracer for Procio {
    fn trace(
        &self,
        program: &OsStr,
        args: &[String],
        cwd: &Path,
        keep: &[String],
        env: &[(String, String)],
        limit: Duration,
        tools: Option<&Path>,
    ) -> Traced {
        self.trace_quiet(program, args, cwd, keep, env, limit, None, tools)
    }

    fn trace_quiet(
        &self,
        program: &OsStr,
        args: &[String],
        cwd: &Path,
        keep: &[String],
        env: &[(String, String)],
        limit: Duration,
        quiet: Option<Duration>,
        tools: Option<&Path>,
    ) -> Traced {
        static SWEPT: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());
        let base = std::env::temp_dir();
        if SWEPT.lock().unwrap_or_else(|e| e.into_inner()).insert(base.clone()) {
            procio::sweep_temp(&base, "cj-", 3);
        }
        ProcioIn { scratch: base }
            .trace_quiet(program, args, cwd, keep, env, limit, quiet, tools)
    }
}
