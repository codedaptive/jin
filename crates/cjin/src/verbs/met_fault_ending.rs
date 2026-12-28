use cjin_discovery::Refused;
use cjin_runner::RunFault;
use std::time::Instant;

pub(super) fn met_fault_ending(refused: &Refused, named: &dyn Fn(&String) -> String) -> Option<RunFault> {
    if refused.failed.is_empty() {
        return None;
    }
    let first_met = refused.met_faults.iter().min_by_key(|m| m.met);
    let Some(first) = first_met.filter(|first| {
        refused.faulted.is_empty() || refused.temp_met.is_some_and(|temp| first.met < temp)
    }) else {
        let (root, _) = refused.faulted.first()?;
        let lines = ordered_lines(refused, Some(root), named);
        return Some(RunFault::Failed(format!("4:{}", lines.join("\n"))));
    };
    let root = refused.failed.iter().find(|source| refused.listing_why(source).contains(&first.cause));
    let mut lines = ordered_lines(refused, root, named);
    if root.is_none() {
        lines.push(first.cause.clone());
    }
    Some(RunFault::Failed(first.fault.error(&lines.join("\n"))))
}

fn ordered_lines(refused: &Refused, ending: Option<&String>, named: &dyn Fn(&String) -> String) -> Vec<String> {
    let mut roots: Vec<_> = refused.failed.iter().filter(|source| Some(*source) != ending).collect();
    roots.sort_by_cached_key(|source| {
        let met = moment(refused, source);
        (met.is_none(), met)
    });
    roots.into_iter().chain(ending).map(named).collect()
}

fn moment(refused: &Refused, source: &str) -> Option<Instant> {
    if refused.faulted.iter().any(|(root, _)| root == source) {
        return refused.temp_met;
    }
    let why = refused.listing_why(source);
    refused.met_faults.iter().filter(|m| why.contains(&m.cause)).map(|m| m.met).min()
}
