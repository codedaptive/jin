use cjin_cases::{RunnerConfig, TestCase, ToolFault};
use cjin_rows::Row;
use cjin_runner::{Discovery, ListingError, RunFault, Runner, Uncollected};

#[derive(Default)]
pub(crate) struct ToolListing {
    pub(crate) named: Vec<Uncollected>,
    pub(crate) test_files: Vec<(String, String)>,
    unfiled_reads: Vec<Row>,
}

impl ToolListing {
    pub(crate) fn list(&mut self, tool: &dyn Runner, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let mut found = tool.list(runner, root)?;
        self.named = std::mem::take(&mut found.uncollected);
        match files_of(&found.tests, runner, tool) {
            Ok(files) => self.test_files = files,
            Err(error) => {
                self.unfiled_reads = found.rows;
                return Err(error);
            }
        }
        Ok(found)
    }

    pub(crate) fn reads<'a>(&'a self, listed: &'a Result<Discovery, Box<ListingError>>) -> &'a [Row] {
        match listed.as_ref().map_err(|error| &**error) {
            Ok(found) => &found.rows,
            Err(ListingError::Failed { reads, .. }) => reads,
            Err(_) => &self.unfiled_reads,
        }
    }
}

fn files_of(ids: &[String], runner: &RunnerConfig, tool: &dyn Runner) -> Result<Vec<(String, String)>, ListingError> {
    ids.iter().map(|id| {
        let incomplete = |why: &str| ListingError::Fatal(ToolFault::listing_incomplete().error(&format!("{id}: {why}")));
        let case = TestCase::parse(id, runner).ok_or_else(|| incomplete("not a test id of this runner"))?;
        match tool.file_of(&case) {
            Ok(file) => Ok((id.clone(), file)),
            Err(RunFault::Failed(why)) => {
                let cause = ToolFault::from_text(&why).and_then(|_| ToolFault::cause(&why));
                Err(incomplete(cause.as_deref().unwrap_or(&why)))
            }
            Err(stopped) => Err(stopped.into()),
        }
    }).collect()
}
