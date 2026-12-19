use crate::prove::Run;
use crate::scope::within;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn target_contains(&self, case: &TestCase, folder: &[String], file: &str) -> bool {
        let kind = self.world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
        contains(self.world.runners.runner(kind).builds_from(case, file), folder, file)
    }
}

fn contains(built: Option<bool>, folder: &[String], file: &str) -> bool {
    built.unwrap_or_else(|| within(folder, file))
}

#[cfg(test)]
#[path = "target_contains_tests.rs"]
mod tests;
