use crate::prove::Run;
use crate::scope::Scope;
use crate::wide_reason::TING;
use crate::{Ask, BoundedRows, World};
use cjin_discovery::MissingStore;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn attempt(
    world: &World, missing: &MissingStore, bound: &BoundedRows, ask: &Ask,
    no_ting: bool, report: &mut Report, state: &mut crate::attempt_state::AttemptState,
) -> Result<(), String> {
    let scope = Scope::open(world, ask, no_ting, !no_ting, &mut report.findings)?;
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
        no_receipt: BTreeSet::new(),
        spared: BTreeMap::new(), skipped_listings: BTreeSet::new(), unkept_listings: BTreeMap::new(),
    };
    let walked = run.walk(report).and(run.report_holds(report, false));
    *state.proved = std::mem::take(&mut run.proved);
    state.proved.listings_saved = crate::root_listings_saved::root_listings_saved(world.config, &missing.saved_listings());
    if !run.unlistable_nodes.is_empty() {
        *state.unlistable = true;
        report.total_unknown = true;
    }
    report.remaining = report.pending.len();
    report.inventory = report.answered.len() + report.held + report.ran.len() + report.pending.len();
    run.left_out_names.extend(report.left_out.iter().map(|(_, path)| path.clone()));
    if let Err(error) = walked {
        report.total_unknown = true;
        if !cjin_runner::ended_by_stop(&error) || cjin_cases::ToolFault::from_text(&error).is_some() {
            return Err(error);
        }
        report.findings.push(error.strip_prefix(TING).unwrap_or(&error).to_owned());
    }
    report.total_unknown = report.total_unknown || !run.failed.is_empty() || !run.unlisted.is_empty();
    report.exit = cjin_report::finish::exit_code(report);
    if report.refusal.is_some() && report.faults.is_empty() {
        report.add_fault(cjin_cases::ToolFault::internal());
    }
    Ok(())
}
