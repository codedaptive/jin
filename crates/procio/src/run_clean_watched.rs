use std::io::{self, Write};
use std::process::Child;
use std::time::{Duration, Instant};

use crate::clean_run::CleanRun;
use crate::kept_env::kept_env;
use crate::make_scratch_home::make_scratch_home;
use crate::measured::Measured;
use crate::other_load::other_load;
use crate::outcome::Outcome;
use crate::read_machine_cpu::read_machine_cpu;
use crate::remove_scratch_home::remove_scratch_home;
use crate::run_report::RunReport;
use crate::scratch_env::scratch_env;
use crate::spawn_logged::spawn_logged;
use crate::RunSpec;

pub(crate) fn run_clean_watched(
    spec: &RunSpec,
    clean: &CleanRun,
    watch: impl FnOnce(&RunSpec, &mut Child, Instant) -> (Outcome, Option<Duration>),
) -> Measured<RunReport> {
    let start = Instant::now();
    let before = read_machine_cpu();
    let home = if clean.scratch_home {
        match make_scratch_home() {
            Ok(home) => Some(home),
            Err(error) => {
                let reason = format!("could not make the scratch home: {error}");
                let run = RunReport { outcome: Outcome::CouldNotStart { reason }, wall: start.elapsed(), cpu: None };
                return Measured { run, other_load: None };
            }
        }
    } else {
        None
    };
    let kept = clean.keep_env.as_ref().map(|keep| kept_env(keep, std::env::vars_os(), cfg!(windows)));
    let extra = home.as_deref().map(scratch_env).unwrap_or_default();
    let (outcome, cpu) = match spawn_logged(&spec.cmd, &spec.log, spec.stderr_log.as_deref(), kept.as_deref(), &extra)
    {
        Ok(mut child) => watch(spec, &mut child, start),
        Err(outcome) => (outcome, None),
    };
    if let Some(home) = home {
        if let Err(error) = remove_scratch_home(&home) {
            let _ = writeln!(io::stderr(), "could not remove the scratch home {}: {error}", home.display());
        }
    }
    let wall = start.elapsed();
    let after = read_machine_cpu();
    let other_load = other_load(before.as_ref(), after.as_ref(), cpu, wall);
    Measured { run: RunReport { outcome, wall, cpu }, other_load }
}
