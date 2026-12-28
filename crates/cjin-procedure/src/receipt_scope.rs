use crate::bounded_rows::BoundedRows;
use crate::walk::Walk;
use crate::scope::Scope;
use crate::{Ask, World};
use cjin_discovery::MissingStore;
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_runner::RunFault;
use std::collections::BTreeSet;

pub(crate) fn receipt_scope<'a>(
    world: &'a World<'a>, level: &str, zone: Option<&str>, report: &mut Report, base: std::time::Instant,
    bounded: &'a BoundedRows<'a>, store: &'a MissingStore<'a>,
) -> Result<Walk<'a>, RunFault> {
    let ask = Ask { level: level.to_string(), zone: zone.map(String::from), base: "HEAD".into(), full: true, ..Ask::default() };
    let scope = Scope::for_receipts(world, &ask)?;
    let mut uncovered = BTreeSet::new();
    for (node, _, line) in crate::uncovered::uncovered(world, &scope, false)? {
        uncovered.insert(node);
        report.findings.push(line);
    }
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = crate::failing::unsettled(world, &scope)?;
    unsettled.retain(|test| !ignored.contains(test));
    let mut nodes = scope.zones.clone();
    if scope.root {
        nodes.push(ROOT.to_string());
    }
    let (present, _) = crate::split_roots::split_roots(&world.config.runners, &scope.left_out, &scope.left_out_folders);
    let failures = crate::unlistable_nodes::unlistable_nodes(
        world.store, &scope.states, &scope.left_out, &scope.left_out_folders, &present,
        nodes.iter().map(String::as_str), &|id, root| scope.overlaps(id, root), &Default::default(),
    )?;
    Ok(Walk { world, scope, base, bounded, store, unsettled, uncovered, nodes, failures })
}
