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
    use std::io::{self, Write};
    use std::time::Instant;

    use crate::kept_env::kept_env;
    use crate::make_scratch_home::make_scratch_home;
    use crate::other_load::other_load;
    use crate::outcome::Outcome;
    use crate::read_machine_cpu::read_machine_cpu;
    use crate::remove_scratch_home::remove_scratch_home;
    use crate::run_report::RunReport;
    use crate::scratch_env::scratch_env;
    use crate::trace::linux::spawn_traced::spawn_traced;
    use crate::trace::linux::traced_start::TracedStart;
    use crate::trace::linux::tracer::Tracer;
    use crate::trace::linux::watch_traced::watch_traced;
    use crate::watch_run::watch_run;

    let start = Instant::now();
    let before = read_machine_cpu();
    let mut processes = Default::default();
    let mut read = BTreeSet::new();
    let mut kinds = std::collections::BTreeMap::new();
    let mut unseen = Vec::new();
    let mut leftovers = Vec::new();
    let home = if clean.scratch_home {
        match make_scratch_home() {
            Ok(home) => Some(home),
            Err(error) => {
                let reason = format!("could not make the scratch home: {error}");
                let report = RunReport { outcome: Outcome::CouldNotStart { reason }, wall: start.elapsed(), cpu: None };
                return Measured { run: TracedRun { report, processes, read, kinds: Default::default(), leftovers, unseen }, other_load: None };
            }
        }
    } else {
        None
    };
    let kept = clean.keep_env.as_ref().map(|keep| kept_env(keep, std::env::vars_os(), false));
    let extra = home.as_deref().map(scratch_env).unwrap_or_default();
    let untraced = |why: UnseenWhy| Unseen { program: PathBuf::from(&spec.cmd.program), why };
    let (outcome, cpu) = match spawn_traced(spec, kept.as_deref(), &extra) {
        Err(outcome) => (outcome, None),
        Ok(TracedStart::Forbidden(mut child)) => {
            unseen.push(untraced(UnseenWhy::TraceForbidden));
            watch_run(spec, &mut child, start, &|| vec![], &mut leftovers)
        }
        Ok(TracedStart::Traced(mut child)) => match Tracer::start(child.id() as i32) {
            Some(mut tracer) => {
                tracer.named_reads = spec.cmd.env.iter().any(|(key, value)| key == "JIN_NAMED_READS" && value == "1");
                let watched = watch_traced(spec, &mut tracer, start, &mut leftovers);
                processes = tracer.processes;
                read = tracer.read;
                kinds = tracer.kinds;
                unseen.append(&mut tracer.unseen);
                watched
            }
            None => {
                unseen.push(untraced(UnseenWhy::TracerCannotStart));
                watch_run(spec, &mut child, start, &|| vec![], &mut leftovers)
            }
        },
    };
    if let Some(home) = home {
        if let Err(error) = remove_scratch_home(&home) {
            let _ = writeln!(io::stderr(), "could not remove the scratch home {}: {error}", home.display());
        }
    }
    let wall = start.elapsed();
    let after = read_machine_cpu();
    let other_load = other_load(before.as_ref(), after.as_ref(), cpu, wall);
    Measured { run: TracedRun { report: RunReport { outcome, wall, cpu }, processes, read, kinds, leftovers, unseen }, other_load }
}
