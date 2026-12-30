use cjin_cases::{RunnerConfig, TestCase, ToolFault};
use cjin_runner::{ListingError, RunFault, Runner};

pub(super) fn files_of(ids: &[String], runner: &RunnerConfig, tool: &dyn Runner) -> Result<Vec<(String, String)>, ListingError> {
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
