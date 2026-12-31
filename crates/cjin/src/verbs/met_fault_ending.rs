use super::at_init::at_init;
use super::by_moment::by_moment;
use super::ending_fault::ending_fault;
use super::root_moment::root_moment;
use cjin_discovery::Refused;
use cjin_runner::{MetFault, RunFault};

pub(super) fn met_fault_ending(refused: &Refused, named: &dyn Fn(&String) -> String) -> Option<RunFault> {
    let met = cjin_runner::met_in_order(&refused.met_faults);
    let ending = ending_fault(&met, if refused.faulted.is_empty() { None } else { refused.temp_met });
    let root_for = |fault: &MetFault| {
        refused.failed.iter().find(|source| refused.listing_why(source).contains(&fault.cause))
    };
    let root = match ending {
        Some(first) => root_for(first),
        None => Some(&refused.faulted.first()?.0),
    };
    let mut entries: Vec<_> = refused.failed.iter().filter(|source| Some(*source) != root)
        .map(|source| (root_moment(refused, source), named(source))).collect();
    for fault in met {
        if ending.is_some_and(|e| std::ptr::eq(e, fault)) {
            continue;
        }
        if root_for(fault).is_none() {
            entries.push((Some(fault.met), fault.cause.clone()));
        }
        entries.push((Some(fault.met), at_init(&fault.fault).line()));
    }
    let mut lines = by_moment(entries);
    lines.extend(root.map(named));
    let Some(first) = ending else {
        return Some(RunFault::Failed(format!("4:{}", lines.join("\n"))));
    };
    if root.is_none() {
        lines.push(first.cause.clone());
    }
    Some(RunFault::Failed(at_init(&first.fault).error(&lines.join("\n"))))
}
