use crate::{bounded_listing::bounded_listing, gone_files::gone_files, gone_tests::gone_tests, Refused};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
use cjin_runner::{ListingError, Runner};
use cjin_store::Inventories;
use crate::MissingStore;

impl Refused {
    pub(crate) fn refuse_listing(
        &mut self, error: ListingError, runner: &RunnerConfig, root: &str, tool: &dyn Runner,
        db: &MissingStore, current: &dyn Fn(&Row) -> String, picked: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<TestCase>, String> {
        let source = format!("{}:{root}", runner.name);
        match error {
            ListingError::Fatal(error) => self.refuse_fatal(&runner.name, root, error, db, current)?,
            ListingError::Pending { message, tests, tracer_fault: true, fault, .. } => {
                self.met_faults.extend(fault);
                self.messages.push(format!("{source}: {}", bounded_listing(&message)));
                self.whole.push(format!("{source}: {message}"));
                self.tracer_faulted.push(source);
                return Ok(unique_cases(&tests, runner).collect());
            }
            ListingError::Pending { message, mut tests, tracer_fault: false, fault, .. } => {
                self.met_faults.extend(fault);
                self.failed.push(source.clone());
                let stored = db.inventories_of(&source)?;
                let mut known = stored.clone();
                known.extend(crate::enclosing_inventories::enclosing_inventories(db, &runner.name, root)?);
                let reason = self.pending_reason(&source, message, gone_files(current, db, &known), picked);
                let gone = gone_tests(tool, runner, &stored, current)?;
                tests.extend(stored.into_iter().flat_map(|inv| inv.tests).filter(|id| !gone.contains(id)));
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
