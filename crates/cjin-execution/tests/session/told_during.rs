use cjin_tracer::{Traced, Tracer};
use std::ffi::OsStr;
use std::path::Path;
use std::time::{Duration, Instant};
use tracer_fake::Fake;

pub(crate) struct ToldDuring {
    pub(crate) reports: Fake,
    pub(crate) until: Option<Instant>,
}

impl Tracer for ToldDuring {
    fn trace(
        &self, program: &OsStr, args: &[String], cwd: &Path, keep: &[String], env: &[(String, String)],
        limit: Duration, tools: Option<&Path>,
    ) -> Traced {
        let run = self.reports.trace(program, args, cwd, keep, env, limit, tools);
        if run.told && !run.refused {
            if let Some(until) = self.until {
                std::thread::sleep(until.saturating_duration_since(Instant::now()));
            }
            cjin_runner::request_stop();
        }
        run
    }
}
