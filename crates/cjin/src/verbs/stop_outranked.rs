use cjin_discovery::{met_before_stop, Refused};
use cjin_runner::RunFault;

pub(super) fn stop_outranked(
    refused: &Refused, stop: RunFault, named: &dyn Fn(&String) -> String, said: &mut Vec<String>,
) -> RunFault {
    let (early, late): (Vec<_>, Vec<_>) = refused.met_faults.iter()
        .partition(|m| met_before_stop(m.met, refused.stopped_at));
    let late = late.into_iter().flat_map(|m| [m.cause.clone(), m.fault.line()]);
    let mut faults = early.into_iter()
        .map(|m| format!("{}\n{}", m.cause, m.fault.line()))
        .chain(refused.faulted.iter().map(|(source, _)| named(source)));
    let failed: Vec<String> = refused.failed.iter()
        .filter(|s| !refused.faulted.iter().any(|(source, _)| source == *s))
        .filter(|s| refused.stopped.as_ref().is_none_or(|(source, ..)| source != *s))
        .map(named).collect();
    let Some(first) = faults.next() else {
        said.extend(failed.into_iter().chain(late));
        return stop;
    };
    let lines: Vec<String> = std::iter::once(stop.message()).filter(|s| !s.is_empty()).map(str::to_owned)
        .chain(failed).chain(faults).chain(late).chain([first]).collect();
    RunFault::Failed(format!("4:{}", lines.join("\n")))
}
