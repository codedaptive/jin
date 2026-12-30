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

pub(crate) fn run_traced_linux(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    {
        traced(spec, clean)
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        crate::trace::untraced::untraced(spec, clean, None)
    }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn traced(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    use std::time::Instant;

    use crate::kept_env::kept_env;
    use crate::limit_met::limit_met;
    use crate::make_scratch_home::make_scratch_home;
    use crate::other_load::other_load;
    use crate::outcome::Outcome;
    use crate::read_machine_cpu::read_machine_cpu;
    use crate::read_refusal::read_refusal;
    use crate::remove_entry::remove_entry;
    use crate::run_report::RunReport;
    use crate::scratch_env::scratch_env;
    use crate::start_moment::start_moment;
    use crate::trace::linux::hand_off_unread::hand_off_unread;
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
    let mut unresolved = BTreeSet::new();
    let mut unseen = Vec::new();
    let home = if clean.scratch_home {
        match make_scratch_home() {
            Ok(home) => Some(home),
            Err(fault) => {
                let start_failed = Some(Instant::now());
                let report = RunReport {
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
                return Measured { run: TracedRun { report, processes, read, kinds: Default::default(), unresolved, removed: Default::default(), renamed: Default::default(), unresolved_removed: Default::default(), unresolved_rename_from: Default::default(), unresolved_rename_to: Default::default(), unseen }, other_load: None };
            }
        }
    } else {
        None
    };
    let kept = clean.keep_env.as_ref().map(|keep| kept_env(keep, std::env::vars_os(), false));
    let extra = home.as_deref().map(scratch_env).unwrap_or_default();
    let untraced = |why: UnseenWhy| Unseen { program: PathBuf::from(&spec.cmd.program), why };
    let mut start_failed = None;
    let mut tracer_fault = None;
    let Watched { outcome, cpu, mut seen, ended_by_jin } = match spawn_traced(spec, kept.as_deref(), &extra, read_refusal) {
        Err(outcome) => {
            start_failed = Some(Instant::now());
            Watched { outcome, cpu: None, seen: None, ended_by_jin: false }
        }
        Ok(TracedStart::Forbidden(mut child)) => {
            unseen.push(untraced(UnseenWhy::TraceForbidden));
            watch_run(spec, &mut child, start, &|| vec![])
        }
        Ok(TracedStart::Unread(mut child, error)) => {
            tracer_fault = Some((Instant::now(), format!("could not read the tracer's pipe: {error}")));
            unseen.push(untraced(UnseenWhy::TracerCannotStart(None)));
            hand_off_unread(spec, &mut child, start)
        }
        Ok(TracedStart::Traced(mut child)) => match Tracer::start(child.id() as i32) {
            Some(mut tracer) => {
                tracer.named_reads = spec.cmd.env.iter().any(|(key, value)| key == "JIN_NAMED_READS" && value == "1");
                let watched = watch_traced(spec, &mut tracer, start);
                processes = tracer.processes;
                read = tracer.read;
                kinds = tracer.kinds;
                unresolved = tracer.unresolved;
                unseen.append(&mut tracer.unseen);
                watched
            }
            None => {
                unseen.push(untraced(UnseenWhy::TracerCannotStart(None)));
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
    let (wall, limit_met) = limit_met(&outcome, start, Instant::now(), spec.limit);
    let after = read_machine_cpu();
    let other_load = other_load(before.as_ref(), after.as_ref(), cpu, wall);
    let report = RunReport {
        limit_met,
        outcome,
        wall,
        cpu,
        seen,
        start_failed,
        ended_by_jin,
        tracer_fault,
        no_temp_folder: None,
    };
    let removed = processes.values().flat_map(|p| p.removed.iter().cloned()).collect();
    let renamed = processes.values().flat_map(|p| p.renamed.iter()).map(|(to, from)| (to.clone(), from.clone())).collect();
    let unresolved_removed = processes.values().flat_map(|p| p.unresolved_removed.iter().cloned()).collect();
    let unresolved_rename_from = processes.values().flat_map(|p| p.unresolved_rename_from.iter().cloned()).collect();
    let unresolved_rename_to = processes.values().flat_map(|p| p.unresolved_rename_to.iter().cloned()).collect();
    Measured { run: TracedRun { report, processes, read, kinds, unresolved, removed, renamed, unresolved_removed, unresolved_rename_from, unresolved_rename_to, unseen }, other_load }
}
