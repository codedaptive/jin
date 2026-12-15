//! The one procedure.
use crate::level::Step;
use crate::scope::Scope;
use crate::{Ask, Proved, World};
use cjin_nodes::ROOT;
use cjin_report::Report;
use std::collections::BTreeSet;

/// One proof under way: what it works over and asks for, its scope, the estimates of the tests run so far, the product
/// files already reported, and what it leaves its caller.
pub(crate) struct Run<'a> {
    pub world: &'a World<'a>,
    pub ask: &'a Ask,
    pub scope: Scope,
    pub spent: Vec<i64>,
    pub product: BTreeSet<String>,
    pub proved: Proved,
    /// A listing named a test of a file that no longer exists.
    pub gone: bool,
}

/// Proves the change at `ask.level` into `report`, whose exit it sets. Each zone the change touches (every zone with
/// `full`), from its lowest level up to the level asked or the top zone level: a receipt that matches is trusted;
/// otherwise the tests the change needs run and the receipt is written when every test of the level holds; a level
/// that does not hold blocks the levels above it. When the level asked is above the zones and every visited zone
/// holds, the repository node's tests the same way. Err `3:` when Jin refuses, with the cause and the fix; `4:` when
/// it cannot run.
pub fn prove(world: &World, ask: &Ask, report: &mut Report) -> Result<Proved, String> {
    let scope = Scope::open(world, ask, &mut report.findings)?;
    let mut run = Run { world, ask, scope, spent: Vec::new(), product: BTreeSet::new(), proved: Proved::default(), gone: false };
    let result = run.walk(report);
    world.runners.finish();
    result?;
    report.remaining = report.pending.len();
    report.inventory = report.answered.len() + report.ran.len() + report.pending.len();
    report.exit = if run.gone && report.refusal.is_none() { 1 } else { cjin_report::finish::exit_code(report, run.proved.tracer_fault) };
    Ok(run.proved)
}

impl Run<'_> {
    fn walk(&mut self, report: &mut Report) -> Result<(), String> {
        if !self.scope.zones.is_empty() {
            report.findings.push("Ting cannot yet tell whether the change reaches a zone's public interface.".into());
        }
        let mut tops = Vec::new();
        let mut blocked = Vec::new();
        for zone in self.scope.zones.clone() {
            let levels = self.scope.zone_levels.clone();
            match self.climb(&zone, &levels, Vec::new(), report)? {
                Ok(top) => tops.extend(top),
                Err(why) => blocked.push(why),
            }
        }
        let levels = self.scope.repo_levels.clone();
        let quiet = levels.iter().all(|level| {
            self.scope.changed.get(&(ROOT.to_string(), level.clone())).is_none_or(|c| c.is_empty())
        });
        if levels.is_empty() || quiet && !self.ask.full && self.scope.zones.is_empty() {
            return Ok(());
        }
        if !blocked.is_empty() {
            for level in &levels {
                report.not_run.push(format!("{ROOT} {level}: not run; {}.", blocked.join("; ")));
            }
            return Ok(());
        }
        self.climb(ROOT, &levels, tops, report)?.ok();
        Ok(())
    }

    /// Node `id` from the first of `levels` up: Ok with the receipt of the last level that holds (none under
    /// `--plan`), or Err with why a level did not hold; the levels above it are reported as not run.
    fn climb(&mut self, id: &str, levels: &[String], children: Vec<String>, report: &mut Report)
        -> Result<Result<Option<String>, String>, String> {
        let mut below = children;
        let mut top = None;
        for (at, level) in levels.iter().enumerate() {
            match self.level(id, level, below.clone(), report)? {
                Step::Holds(receipt) => {
                    below = receipt.iter().cloned().collect();
                    top = receipt;
                }
                Step::Blocked(why) => {
                    for above in &levels[at + 1..] {
                        report.not_run.push(format!("{id} {above}: not run; {why}."));
                    }
                    return Ok(Err(why));
                }
            }
        }
        Ok(Ok(top))
    }
}
