use crate::uncovered::uncovered;
use crate::{scope::Scope, World};
use cjin_report::Report;
use std::collections::BTreeSet;

pub(crate) fn refuse_uncovered(world: &World, scope: &Scope, report: &mut Report) -> Result<BTreeSet<String>, cjin_runner::RunFault> {
    let found = uncovered(world, scope, true)?;
    if found.is_empty() {
        return Ok(BTreeSet::new());
    }
    report.total_unknown = true;
    let mut fault = cjin_cases::ToolFault::new(
        "no-runner",
        "a runner of the file's kind whose roots hold it (for Swift, a root at its package), or the file's folder added to a runner's roots",
    );
    let mut nodes = BTreeSet::new();
    for (node, file, line) in found {
        nodes.insert(node);
        fault.paths.push(file);
        report.findings.push(line);
    }
    report.add_fault(fault);
    Ok(nodes)
}
