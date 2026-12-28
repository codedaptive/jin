use super::ending_last::ending_last;
use cjin_discovery::Refused;
use cjin_runner::RunFault;

pub(super) fn met_fault_ending(refused: &Refused, named: &dyn Fn(&String) -> String) -> Option<RunFault> {
    if refused.failed.is_empty() {
        return None;
    }
    let first = refused.met_faults.iter().min_by_key(|m| m.met)?;
    let root = refused.failed.iter().find(|source| refused.listing_why(source).contains(&first.cause));
    let lines: Vec<String> = match root {
        Some(root) => ending_last(&refused.failed, root).into_iter().map(named).collect(),
        None => refused.failed.iter().map(named).chain([first.cause.clone()]).collect(),
    };
    Some(RunFault::Failed(first.fault.error(&lines.join("\n"))))
}
