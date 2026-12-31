use crate::uncovered::uncovered;
use crate::{scope::Scope, World};
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn refuse_uncovered(
    world: &World, scope: &Scope, report: &mut Report, reach: &dyn Fn(&str) -> Option<bool>, only: Option<&BTreeSet<String>>,
) -> Result<(BTreeSet<String>, BTreeMap<String, String>), cjin_runner::RunFault> {
    let mut fault = cjin_cases::ToolFault::new(
        "no-runner",
        "a runner of the file's kind whose roots hold it (for Swift, a root at its package), or the file's folder added to a runner's roots",
    );
    let mut nodes = BTreeSet::new();
    let mut deferred = BTreeMap::new();
    for (node, file, line) in uncovered(world, scope, Some(reach), only)? {
        let Some(line) = line else {
            deferred.insert(file, node);
            continue;
        };
        nodes.insert(node);
        fault.paths.push(file);
        report.findings.push(line);
    }
    if !nodes.is_empty() {
        report.total_unknown = true;
        report.add_fault(fault);
    }
    Ok((nodes, deferred))
}
