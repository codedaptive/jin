mod ended;
#[cfg(test)]
mod ended_tests;
mod test_tmp;
#[cfg(test)]
mod test_tmp_tests;
mod untraced;
#[cfg(test)]
mod untraced_tests;

mod procio_in;
pub use procio_in::ProcioIn;

use cjin_tracer::{Traced, Tracer};
use std::path::Path;
use std::time::Duration;

pub struct Procio;
impl Tracer for Procio {
    fn trace(
        &self,
        program: &str,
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
        program: &str,
        args: &[String],
        cwd: &Path,
        keep: &[String],
        env: &[(String, String)],
        limit: Duration,
        quiet: Option<Duration>,
        tools: Option<&Path>,
    ) -> Traced {
        ProcioIn { scratch: "/tmp".into() }
            .trace_quiet(program, args, cwd, keep, env, limit, quiet, tools)
    }
}
