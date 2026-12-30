use super::files_of::files_of;
use super::ToolListing;
use cjin_cases::RunnerConfig;
use cjin_runner::{Discovery, ListingError, Runner};

impl ToolListing {
    pub(crate) fn list(&mut self, tool: &dyn Runner, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let mut found = tool.list(runner, root)?;
        self.named = std::mem::take(&mut found.uncollected);
        self.evidence = std::mem::take(&mut found.evidence);
        match files_of(&found.tests, runner, tool) {
            Ok(files) => self.test_files = files,
            Err(error) => {
                self.unfiled_reads = found.rows;
                return Err(error);
            }
        }
        Ok(found)
    }
}
