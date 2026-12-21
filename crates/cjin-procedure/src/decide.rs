use crate::failing::failing;
use crate::prove::{Decision, Run};
use crate::select::{select, Selection};
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn decide(&self, id: &str, level: &str, report: &mut Report) -> Result<Decision, String> {
        let world = self.world;
        let (code, now) = self.scope.code(id);
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let unrun = if self.ask.include_ignored { self.unrun_ignored(id, level)? } else { Vec::new() };
        let failing = failing(world, &self.scope, id, level, &changed, &self.unsettled)?;
        let current = world.store.receipt_for(id, level, &code).map_err(|e| format!("4:{e}"))?;
        let mut left = Vec::new();
        let mut trusted = None;
        if let Some(receipt) = &current {
            left = crate::left_by::left_by(receipt, &now);
            trusted = self.trust_receipt(receipt, &changed, unrun.len(), &failing, &left, report)?;
        }
        let full = self.ask.full.then_some(self.ask.because.as_str());
        let mut picked = match trusted {
            Some(Decision::Picked(picked)) => picked,
            Some(holds) => return Ok(holds),
            None => select(world, &self.scope, id, level, &changed, full, &self.ignored, self.ask.include_ignored, &mut report.findings)?,
        };
        for file in left.iter().filter(|file| self.scope.owns(id, level, file)) {
            Selection::add(&mut picked.files, file, "left out by the receipt's folder".into());
        }
        let unstored = current.as_ref().and_then(|r| crate::holds::unstored(self.missing, r)).unwrap_or_default();
        for test in unstored {
            Selection::add(&mut picked.ids, &test, "the result its receipt held is no longer stored".into());
        }
        for test in unrun {
            Selection::add(&mut picked.ids, &test, "ignored, with no stored pass (--include-ignored)".into());
        }
        for (test, failure) in failing {
            Selection::add(&mut picked.ids, &test, format!("{}{failure} for the code now", crate::failing::STORED));
            picked.failure_holds.insert(test.clone(), failure.holds);
            report.last_results.insert(test, failure.outcome);
        }
        crate::absent_picks::absent_picks(world, &self.scope, &mut picked)?;
        Ok(Decision::Picked(picked))
    }
}
