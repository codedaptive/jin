use crate::bounded_rows::BoundedRows;
use crate::walk::Walk;
use crate::scope::Scope;
use crate::{Ask, World};
use cjin_discovery::MissingStore;
use cjin_nodes::ROOT;
use cjin_runner::RunFault;

pub(crate) fn receipt_scope<'a>(
    world: &'a World<'a>, level: &str, zone: Option<&str>, commit: &str, base: std::time::Instant,
    bounded: &'a BoundedRows<'a>, store: &'a MissingStore<'a>,
) -> Result<Walk<'a>, RunFault> {
    let ask = Ask { level: level.to_string(), zone: zone.map(String::from), base: "HEAD".into(), commit: commit.into(), full: true, ..Ask::default() };
    let mut scope = Scope::for_receipts(world, store, &ask)?;
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = crate::failing::unsettled(world, &mut scope)?;
    unsettled.retain(|test| !ignored.contains(test));
    let mut nodes = scope.zones.clone();
    if scope.root {
        nodes.push(ROOT.to_string());
    }
    let (present, _) = crate::split_roots::split_roots(&world.config.runners, &scope.left_out, &scope.left_out_folders);
    let overlaps = |id: &str, root: &str| scope.overlaps(id, root);
    let parts = |id: &str, runner: &cjin_cases::RunnerConfig, root: &str| crate::node_parts::node_parts(&scope.tree, id, runner, root);
    let failures = crate::unlistable_nodes::unlistable_nodes(
        world.store, &|row| world.rows.current(row), &world.config.runners, &present,
        nodes.iter().map(String::as_str), &overlaps, &parts, &Default::default(),
    )?;
    let unkept = crate::unkept_roots::unkept_roots(
        world.store, &scope.states, &world.config.runners, &present,
        nodes.iter().map(String::as_str), &overlaps, &parts,
    )?;
    Ok(Walk { world, scope, base, bounded, store, unsettled, nodes, failures, unkept })
}
