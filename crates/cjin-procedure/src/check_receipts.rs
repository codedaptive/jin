use crate::bounded_rows::BoundedRows;
use crate::failed_fault::failed_fault;
use crate::receipt_scope::receipt_scope;
use crate::record_fault::record_fault;
use crate::walk::Walk;
use crate::walk_step::WalkStep;
use crate::wide_reason::TING;
use crate::World;
use cjin_discovery::MissingStore;
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_runner::RunFault;
use std::collections::BTreeSet;

pub(crate) fn check_receipts(
    world: &World, level: &str, zone: Option<&str>, commit: &str, report: &mut Report, base: std::time::Instant,
    bounded: &BoundedRows<'_>, store: &MissingStore,
) -> Result<(), RunFault> {
    let walk = receipt_scope(world, level, zone, commit, base, bounded, store)?;
    let mut pending = Vec::new();
    let mut named = BTreeSet::new();
    report.exit = 0;
    for id in &walk.nodes {
        if cjin_runner::stop_requested() || store.unusable() { break; }
        name_unkept(&walk, report, id, &mut named);
        if let Some(entries) = walk.failures.get(id) {
            for (source, why) in entries {
                crate::listing_stop::listing_stop(report, crate::unlistable_finding::unlistable_finding(id, source, why));
                mark_unproven(report, &mut pending);
            }
            continue;
        }
        match check_node(&walk, report, id, &mut pending) {
            Ok(true) => (),
            Ok(false) => break,
            Err(error) => {
                record_pending(report, pending);
                return Err(error);
            }
        }
    }
    finish_faults(report, pending, store.unusable())
}

fn name_unkept<'w>(walk: &'w Walk, report: &mut Report, id: &str, named: &mut BTreeSet<&'w str>) {
    let failed = walk.failures.get(id);
    let unnamed = walk.unkept.get(id).into_iter().flatten()
        .filter(|source| !failed.into_iter().flatten().any(|(at, _)| at == *source))
        .filter(|source| named.insert(source.as_str()));
    report.findings.extend(unnamed.map(|source| {
        format!("the tests of {source} are not known because no listing is kept for this code.")
    }));
}

type Pending = Vec<(String, String)>;

fn check_node(walk: &Walk, report: &mut Report, id: &str, pending: &mut Pending) -> Result<bool, RunFault> {
    let (code, now) = walk.scope.code(id);
    for word in if id == ROOT { &walk.scope.repo_levels } else { &walk.scope.zone_levels } {
        match walk.check_word(report, id, word, &code, &now) {
            Ok(WalkStep::Next) => (),
            Ok(WalkStep::Miss) => mark_unproven(report, pending),
            Ok(WalkStep::Told) => return Ok(false),
            Err(error) => defer_fault(pending, error)?,
        }
    }
    Ok(true)
}

fn defer_fault(pending: &mut Pending, error: RunFault) -> Result<(), RunFault> {
    let RunFault::Failed(text) = error else { return Err(error) };
    if text.trim_start_matches(TING).starts_with("1:") || cjin_store::Unusable::of(&text).is_some() {
        return Err(RunFault::Failed(text));
    }
    let (fault, _) = failed_fault(text.trim_start_matches(TING));
    if !pending.iter().any(|(reason, _)| reason == &fault.reason) {
        pending.push((fault.reason, text));
    }
    Ok(())
}

fn mark_unproven(report: &mut Report, pending: &mut Pending) {
    report.exit = 1;
    record_pending(report, pending.drain(..));
}

fn record_pending(report: &mut Report, faults: impl IntoIterator<Item = (String, String)>) {
    for (_, text) in faults {
        record_fault(report, &text, None);
    }
}

fn finish_faults(report: &mut Report, pending: Pending, store_cut: bool) -> Result<(), RunFault> {
    let mut faults = pending.into_iter();
    let Some((_, first)) = faults.next() else { return Ok(()) };
    if store_cut {
        record_fault(report, &first, None);
    }
    record_pending(report, faults);
    Err(RunFault::Failed(first))
}
