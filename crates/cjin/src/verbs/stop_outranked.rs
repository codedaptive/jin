use super::at_init::at_init;
use super::by_moment::by_moment;
use super::ending_fault::ending_fault;
use super::root_moment::root_moment;
use cjin_discovery::{met_before_stop, Refused};
use cjin_runner::{MetFault, RunFault};
use std::time::Instant;

pub(super) fn stop_outranked(
    refused: &Refused, stop: RunFault, named: &dyn Fn(&String) -> String, said: &mut Vec<String>,
) -> RunFault {
    let (mut early, late): (Vec<_>, Vec<_>) = cjin_runner::met_in_order(&refused.met_faults).into_iter()
        .partition(|m| met_before_stop(m.met, refused.stopped_at));
    let roots: Vec<String> = refused.faulted.iter().map(|(source, _)| named(source)).collect();
    let (mut early_roots, late_roots, mut untimed) = match refused.temp_met {
        None => (Vec::new(), Vec::new(), roots),
        Some(temp) if met_before_stop(temp, refused.stopped_at) => (roots, Vec::new(), Vec::new()),
        Some(_) => (Vec::new(), roots, Vec::new()),
    };
    let late = ranked(&late, late_roots, refused.temp_met, |m| vec![m.cause.clone(), at_init(&m.fault).line()]);
    let failed = refused.failed.iter()
        .filter(|s| !refused.faulted.iter().any(|(source, _)| source == *s))
        .filter(|s| refused.stopped.as_ref().is_none_or(|(source, ..)| source != *s));
    let (mut failed_early, mut failed_late) = (Vec::new(), Vec::new());
    for source in failed {
        match root_moment(refused, source) {
            None => untimed.push(named(source)),
            Some(at) if met_before_stop(at, refused.stopped_at) => failed_early.push((Some(at), named(source))),
            Some(at) => failed_late.push((Some(at), named(source))),
        }
    }
    let late = by_moment(failed_late.into_iter().chain(late));
    let Some(first) = take_ending(&mut early, &mut early_roots, refused.temp_met) else {
        said.extend(late.into_iter().chain(untimed));
        return stop;
    };
    let faults = ranked(&early, early_roots, refused.temp_met, |m| vec![early_line(m)]);
    let lines: Vec<String> = std::iter::once(stop.message()).filter(|s| !s.is_empty()).map(str::to_owned)
        .chain(by_moment(failed_early.into_iter().chain(faults))).chain(late).chain(untimed).chain([first]).collect();
    RunFault::Failed(format!("4:{}", lines.join("\n")))
}

fn take_ending(early: &mut Vec<&MetFault>, roots: &mut Vec<String>, temp: Option<Instant>) -> Option<String> {
    match ending_fault(early, if roots.is_empty() { None } else { temp }) {
        Some(ending) => {
            early.retain(|&fault| !std::ptr::eq(ending, fault));
            Some(early_line(ending))
        }
        None if !roots.is_empty() => Some(roots.remove(0)),
        None => None,
    }
}

fn early_line(m: &MetFault) -> String {
    format!("{}\n{}", m.cause, at_init(&m.fault).line())
}

fn ranked(
    met: &[&MetFault], roots: Vec<String>, temp: Option<Instant>, lines: fn(&MetFault) -> Vec<String>,
) -> Vec<(Option<Instant>, String)> {
    let (before, after) = met.split_at(temp.map_or(met.len(), |temp| met.partition_point(|m| m.met < temp)));
    let timed = |m: &&MetFault| {
        let at = m.met;
        lines(m).into_iter().map(move |line| (Some(at), line))
    };
    before.iter().flat_map(timed).chain(roots.into_iter().map(|line| (temp, line)))
        .chain(after.iter().flat_map(timed)).collect()
}
