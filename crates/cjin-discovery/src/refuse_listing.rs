use crate::{bounded_listing::bounded_listing, gone_tests::gone_tests, stranded_lines, Refused};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
use cjin_runner::{ListingError, Runner};
use cjin_store::{Inventories, StoredInventory};
use crate::draft_inventory::DraftInventory;
use crate::draft_outcome::DraftOutcome;
use crate::MissingStore;

fn extend_from_stored(
    tests: &mut Vec<String>, stored: Vec<StoredInventory>, tool: &dyn Runner,
    runner: &RunnerConfig, current: &dyn Fn(&Row) -> String,
) -> Result<(), String> {
    let gone = gone_tests(tool, runner, &stored, current)?;
    tests.extend(stored.into_iter().flat_map(|inv| inv.tests).filter(|id| !gone.contains(id)));
    Ok(())
}

impl Refused {
    pub(crate) fn refuse_listing(
        &mut self, mut error: ListingError, runner: &RunnerConfig, configured: &RunnerConfig, root: &str,
        tool: &dyn Runner, db: &MissingStore, current: &dyn Fn(&Row) -> String, picked: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<TestCase>, String> {
        let source = cjin_cases::source_key(&runner.name, root);
        if let ListingError::Pending { faults, tracer_reason, unkept, .. } = &mut error {
            let start = self.met_faults.len();
            self.add_fault(faults.drain(..), tracer_reason.as_deref());
            let temp = |m: &cjin_runner::MetFault| m.fault.reason == cjin_cases::NO_TEMP_FOLDER;
            if unkept.is_some() {
                self.went_around.extend(self.met_faults.extract_if(start.., |m| !temp(m)));
            }
            let temp_first = self.met_faults.get(start).is_some_and(temp);
            if temp_first && !self.met_faults[..start].iter().any(|m| m.met < self.met_faults[start].met) {
                let first = self.met_faults.remove(start);
                self.temp_met.get_or_insert(first.met);
                self.faulted.push((source.clone(), format!("{}\n{}", first.cause, first.fault.line())));
                self.failed.push(source);
                return Ok(Vec::new());
            }
        }
        match error {
            ListingError::Pending { message, mut tests, tracer_reason, unkept: Some(_), .. } => {
                if let Some(reason) = &tracer_reason {
                    self.messages.push(format!("{source}: {}", bounded_listing(reason)));
                    self.tracer_faulted.push(source.clone());
                }
                let line = format!("{source}: {}", message.lines().next().unwrap_or_default());
                extend_from_stored(&mut tests, db.inventories_of(&source)?, tool, runner, current)?;
                self.unkept.push((source, line, unique_cases(&tests, runner).collect()));
                return Ok(Vec::new());
            }
            ListingError::Fatal(error) => self.refuse_fatal(runner, configured, root, error, None, db, current)?,
            ListingError::FatalTool(m) => {
                self.refuse_fatal(runner, configured, root, m.fault.error(&m.cause), Some(m.met), db, current)?
            }
            ListingError::Failed { message, reads } => {
                if !reads.is_empty() && runner.kind != "swift" && cjin_cases::ToolFault::from_text(&message).is_none() {
                    let key = cjin_rows::registration_key(&reads);
                    let drafted = db.draft_listing_inventory(&source, || DraftInventory {
                        key: key.clone(), rows: reads.clone(), outcome: DraftOutcome::Failed { failure: message.clone() },
                    });
                    if !drafted {
                        db.save_failed_inventory(&source, &key, &reads, &message)?;
                    }
                    self.failed_inventories.push(crate::FailedInventory {
                        source: source.clone(), key, rows: reads, failure: message.clone(),
                    });
                }
                self.seen.push(source);
                self.refuse_fatal(runner, configured, root, message, None, db, current)?
            }
            ListingError::Pending { message, tests, tracer_reason: Some(_), .. } => {
                self.messages.push(format!("{source}: {}", bounded_listing(&message)));
                self.whole.push(format!("{source}: {message}"));
                self.tracer_faulted.push(source);
                return Ok(unique_cases(&tests, runner).collect());
            }
            ListingError::Pending { message, mut tests, tracer_reason: None, .. } => {
                self.failed.push(source.clone());
                let stored = db.inventories_of(&source)?;
                let reason = self.pending_reason(&source, message, stranded_lines(current, db, configured, root), picked);
                extend_from_stored(&mut tests, stored, tool, runner, current)?;
                self.pending.extend(unique_cases(&tests, runner).map(|case| (case, vec![reason.clone()])));
            }
        }
        Ok(Vec::new())
    }

}

fn unique_cases<'a>(ids: &'a [String], runner: &'a RunnerConfig) -> impl Iterator<Item = TestCase> + 'a {
    let mut seen = std::collections::BTreeSet::new();
    ids.iter().filter(move |id| seen.insert(*id)).filter_map(move |id| TestCase::parse(id, runner))
}
