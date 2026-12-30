use std::process::Child;
use std::time::Instant;

use crate::clean_run::CleanRun;
use crate::kept_env::kept_env;
use crate::limit_met::limit_met;
use crate::make_scratch_home::make_scratch_home;
use crate::measured::Measured;
use crate::remove_entry::remove_entry;
use crate::other_load::other_load;
use crate::outcome::Outcome;
use crate::read_machine_cpu::read_machine_cpu;
use crate::run_report::RunReport;
use crate::scratch_env::scratch_env;
use crate::spawn_logged::spawn_logged;
use crate::start_moment::start_moment;
use crate::watched::Watched;
use crate::RunSpec;

pub(crate) fn run_clean_watched(
    spec: &RunSpec,
    clean: &CleanRun,
    watch: impl FnOnce(&RunSpec, &mut Child, Instant) -> Watched,
) -> Measured<RunReport> {
    let start = Instant::now();
    let before = read_machine_cpu();
    let home = if clean.scratch_home {
        match make_scratch_home() {
            Ok(home) => Some(home),
            Err(fault) => {
                let start_failed = Some(Instant::now());
                let run = RunReport {
                    outcome: Outcome::CouldNotStart {
                        reason: format!("could not make the scratch home: {}", fault.message),
                    },
                    wall: start.elapsed(),
                    cpu: None,
                    seen: None,
                    limit_met: None,
                    start_failed,
                    ended_by_jin: false,
                    tracer_fault: None,
                    no_temp_folder: Some(fault),
                };
                return Measured { run, other_load: None };
            }
        }
    } else {
        None
    };
    let kept = clean.keep_env.as_ref().map(|keep| kept_env(keep, std::env::vars_os(), cfg!(windows)));
    let extra = home.as_deref().map(scratch_env).unwrap_or_default();
    let start_failed;
    let Watched { outcome, cpu, seen, ended_by_jin } = match spawn_logged(
        &spec.cmd, &spec.log, spec.stderr_log.as_deref(), kept.as_deref(), &extra,
    ) {
        Ok(mut child) => {
            let mut watched = watch(spec, &mut child, start);
            start_failed = start_moment(&watched.outcome, &mut watched.seen);
            watched
        }
        Err(outcome) => {
            start_failed = Some(Instant::now());
            Watched { outcome, cpu: None, seen: None, ended_by_jin: false }
        }
    };
    if let Some(home) = home {
        remove_entry(&home, true);
    }
    let (wall, limit_met) = limit_met(&outcome, start, Instant::now(), spec.limit);
    let after = read_machine_cpu();
    let other_load = other_load(before.as_ref(), after.as_ref(), cpu, wall);
    Measured {
        run: RunReport {
            limit_met,
            outcome,
            wall,
            cpu,
            seen,
            start_failed,
            ended_by_jin,
            tracer_fault: None,
            no_temp_folder: None,
        },
        other_load,
    }
}
