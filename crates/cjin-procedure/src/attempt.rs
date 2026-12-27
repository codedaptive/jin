use crate::call_scope::call_scope;
use crate::prove::Run;
use crate::scope::Scope;
use crate::{Ask, BoundedRows, World};
use cjin_discovery::MissingStore;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn attempt(
    world: &World, missing: &MissingStore, bound: &BoundedRows, ask: &Ask,
    no_ting: bool, report: &mut Report, state: &mut crate::attempt_state::AttemptState,
) -> Result<(), cjin_runner::RunFault> {
    state.unlisted.clear();
    state.refused.clear();
    let mut touched = None;
    let opened = Scope::open(world, ask, state.paths.clone(), state.until, no_ting, !no_ting, true, &mut report.findings, &mut touched);
    state.call_scope = call_scope(&world.config.zones, ask, touched.as_ref().map(|(zones, root)| (zones.as_slice(), *root)));
    let scope = match opened {
        Err(cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Bound, text)) if !text.starts_with(crate::wide_reason::TING) => {
            crate::bound_stop::bound_stop(world, state, &text, 0, false, report);
            return Ok(());
        }
        other => other?,
    };
    state.call_scope = call_scope(&world.config.zones, ask, Some((scope.zones.as_slice(), scope.root)));
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = if scope.changed.is_empty() { BTreeSet::new() } else { crate::failing::unsettled(world, &scope)? };
    if !ask.include_ignored {
        unsettled.retain(|test| !ignored.contains(test));
    }
    let mut run = Run {
        left_out_names: state.left_out_names,
        bound,
        ignored,
        missing,
        world, ask, scope, decided: BTreeMap::new(), order: Vec::new(), listed: BTreeMap::new(), unlisted: Vec::new(), prepared: BTreeMap::new(), product: BTreeSet::new(),
        proved: std::mem::take(state.proved), wants: BTreeMap::new(), failed: BTreeSet::new(), uncovered: None, unsettled,
        named: BTreeSet::new(), unlistable_nodes: BTreeMap::new(), blocked_nodes: BTreeMap::new(), holds_reported: false,
        no_receipt: BTreeSet::new(), unkept_roots: BTreeSet::new(),
        spared: BTreeMap::new(), skipped_listings: BTreeSet::new(), unkept_listings: BTreeMap::new(), listing_cut: Default::default(), wait_cut: None,
        told: None, placement_causes: Vec::new(), refused_roots: BTreeSet::new(), unreadable_named: BTreeSet::new(),
        unreadable_holders: Vec::new(), unreadable_files: BTreeSet::new(), uncollected_files: BTreeSet::new(),
        picked_uncollected: BTreeSet::new(),
    };
    let walked = run.walk(report);
    run.name_unsaid(report);
    let walked = walked.and(run.report_holds(report, false));
    *state.proved = std::mem::take(&mut run.proved);
    state.proved.listings_saved = crate::root_listings_saved::root_listings_saved(world.config, &missing.saved_listings());
    state.listed.extend(run.listed.keys().cloned());
    state.refused = std::mem::take(&mut run.refused_roots);
    if !run.unlistable_nodes.is_empty() {
        *state.unlistable = true;
        report.total_unknown = true;
    }
    report.remaining = report.pending.len();
    report.inventory = report.answered.len() + report.held + report.ran.len() + report.pending.len();
    run.left_out_names.extend(report.left_out.iter().map(|(_, path)| path.clone()));
    let incomplete = !run.failed.is_empty() || !run.unlisted.is_empty();
    let (cut, wait_cut) = (std::mem::take(&mut run.listing_cut), run.wait_cut.take());
    state.told = state.told.take().or(run.told.take());
    state.placement_causes.append(&mut run.placement_causes);
    *state.unlisted = crate::unlisted_in_scope::unlisted_in_scope(world, state).unwrap_or_default();
    if let Err(error) = walked {
        crate::walk_stop::walk_stop(world, state, error, cut, wait_cut, report)?;
    }
    report.total_unknown = report.total_unknown || incomplete;
    report.exit = cjin_report::finish::exit_code(report);
    if report.refusal.is_some() && report.faults.is_empty() {
        report.add_fault(cjin_cases::ToolFault::internal());
    }
    Ok(())
}
