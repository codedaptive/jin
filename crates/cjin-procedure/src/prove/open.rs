use super::Run;
use crate::scope::Scope;
use crate::{Ask, Proved, World};
use cjin_discovery::MissingStore;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn open<'a>(
    world: &'a World<'a>, missing: &'a MissingStore<'a>, ask: &'a Ask, wide: Option<String>, report: &mut Report,
) -> Result<Run<'a>, String> {
    let scope = Scope::open(world, ask, wide, &mut report.findings)?;
    report.wide = scope.wide.clone();
    let ignored = crate::ignored::stored_ignored(world)?;
    let mut unsettled = if scope.changed.is_empty() { BTreeSet::new() } else { crate::failing::unsettled(world, &scope)? };
    if !ask.include_ignored {
        unsettled.retain(|test| !ignored.contains(test));
    }
    Ok(Run {
        ignored,
        missing,
        world, ask, scope, decided: BTreeMap::new(), order: Vec::new(), listed: BTreeMap::new(), unlisted: Vec::new(), prepared: BTreeMap::new(), product: BTreeSet::new(),
        proved: Proved::default(), wants: BTreeMap::new(), failed: BTreeSet::new(), uncovered: BTreeSet::new(), unsettled,
        named: BTreeSet::new(), stored_failures: BTreeMap::new(), bounded: BTreeSet::new(),
        spared: BTreeMap::new(), left: BTreeMap::new(),
    })
}
