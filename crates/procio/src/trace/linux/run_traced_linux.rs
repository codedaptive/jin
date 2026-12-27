//! `run_traced_linux`: the learning run on Linux, traced with ptrace.
//!
//! No sibling unit tests: it starts and traces a real program and makes and removes real folders, which a unit
//! test may not. Its decoders have their own; it is proved by `tests/trace_linux.rs` on Linux.

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
use std::collections::BTreeSet;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
use std::path::PathBuf;

use crate::clean_run::CleanRun;
use crate::measured::Measured;
use crate::traced_run::TracedRun;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
use crate::unseen::Unseen;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
use crate::unseen_why::UnseenWhy;
use crate::RunSpec;

/// Runs `spec` as `run_clean` does (the environment `clean` asks for, the scratch home made before and removed
/// after, the hang watch, the limit, the tree stop), with the program started under ptrace and every process and
/// thread it starts followed, recording each path one names. ptrace refused for the program is
/// `Unseen { TraceForbidden }`, and the tracer unable to take it over is `Unseen { TracerCannotStart }`; either
/// way the program is named and the run is watched untraced by `watch_run`, so its verdict is still known. While
/// traced, each program of the run that makes a 32-bit call is `Unseen { Compat32 }`, and each whose call could not
/// be read while it was alive `Unseen { ReadLost }`, named by its `/proc/<pid>/exe` (`process <pid>` when that cannot be read), once per program and why. On an
/// architecture whose syscall table the tracer does not read (neither x86_64 nor aarch64) the run is `run_clean`'s,
/// unwatched, with `Unseen { TracerCannotStart }`.
///
/// Every ptrace request comes from the calling thread, the one that started the program: Linux accepts requests
/// on a tracee only from the thread that traces it. The start, the watch and the stop all run on it.
pub(crate) fn run_traced_linux(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    {
        traced(spec, clean)
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        crate::trace::untraced::untraced(spec, clean)
    }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn traced(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    use std::time::Instant;

    use crate::kept_env::kept_env;
    use crate::make_scratch_home::make_scratch_home;
    use crate::other_load::other_load;
    use crate::outcome::Outcome;
    use crate::read_machine_cpu::read_machine_cpu;
    use crate::remove_entry::remove_entry;
    use crate::run_report::RunReport;
    use crate::scratch_env::scratch_env;
    use crate::start_moment::start_moment;
    use crate::trace::linux::spawn_traced::spawn_traced;
    use crate::trace::linux::traced_start::TracedStart;
    use crate::trace::linux::tracer::Tracer;
    use crate::trace::linux::watch_traced::watch_traced;
    use crate::watch_run::watch_run;
    use crate::watched::Watched;

    let start = Instant::now();
    let before = read_machine_cpu();
    let mut processes = Default::default();
    let mut read = BTreeSet::new();
    let mut kinds = std::collections::BTreeMap::new();
    let mut unseen = Vec::new();
    let home = if clean.scratch_home {
        match make_scratch_home() {
            Ok(home) => Some(home),
            Err(error) => {
                let start_failed = Some(Instant::now());
                let reason = format!("could not make the scratch home: {error}");
                let outcome = Outcome::CouldNotStart { reason };
                let report = RunReport {
                    outcome, wall: start.elapsed(), cpu: None, seen: None, start_failed, ended_by_jin: false,
                };
                return Measured { run: TracedRun { report, processes, read, kinds: Default::default(), unseen }, other_load: None };
            }
        }
    } else {
        None
    };
    let kept = clean.keep_env.as_ref().map(|keep| kept_env(keep, std::env::vars_os(), false));
    let extra = home.as_deref().map(scratch_env).unwrap_or_default();
    let untraced = |why: UnseenWhy| Unseen { program: PathBuf::from(&spec.cmd.program), why };
    let mut start_failed = None;
    let Watched { outcome, cpu, mut seen, ended_by_jin } = match spawn_traced(spec, kept.as_deref(), &extra) {
        Err(outcome) => {
            start_failed = Some(Instant::now());
            Watched { outcome, cpu: None, seen: None, ended_by_jin: false }
        }
        Ok(TracedStart::Forbidden(mut child)) => {
            unseen.push(untraced(UnseenWhy::TraceForbidden));
            watch_run(spec, &mut child, start, &|| vec![])
        }
        Ok(TracedStart::Traced(mut child)) => match Tracer::start(child.id() as i32) {
            Some(mut tracer) => {
                tracer.named_reads = spec.cmd.env.iter().any(|(key, value)| key == "JIN_NAMED_READS" && value == "1");
                let watched = watch_traced(spec, &mut tracer, start);
                processes = tracer.processes;
                read = tracer.read;
                kinds = tracer.kinds;
                unseen.append(&mut tracer.unseen);
                watched
            }
            None => {
                unseen.push(untraced(UnseenWhy::TracerCannotStart));
                watch_run(spec, &mut child, start, &|| vec![])
            }
        },
    };
    if start_failed.is_none() {
        start_failed = start_moment(&outcome, &mut seen);
    }
    if let Some(home) = home {
        remove_entry(&home, true);
    }
    let wall = start.elapsed();
    let after = read_machine_cpu();
    let other_load = other_load(before.as_ref(), after.as_ref(), cpu, wall);
    let report = RunReport { outcome, wall, cpu, seen, start_failed, ended_by_jin };
    Measured { run: TracedRun { report, processes, read, kinds, unseen }, other_load }
}
