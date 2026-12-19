use super::ListedTestFiles;
use crate::{listed_as, Known};
use cjin_cases::{path_within, TestCase};

impl ListedTestFiles {
    pub fn place<'a>(
        &mut self, runner: &dyn cjin_runner::Runner, case: &TestCase,
        file: &str, files: impl Iterator<Item = &'a String>,
    ) -> Known {
        if let Some(folder) = file.strip_suffix('/') {
            if let Some(holder) = runner.holder_of(case) {
                self.holders.insert(case.id.clone(), holder);
            }
            self.candidates.extend(files.filter(|f| path_within(folder, f) && runner.may_hold(case, f) != Some(false)).cloned());
            return Known::NoTest;
        }
        let known = listed_as(case, file, runner);
        if known == Known::Test {
            self.candidates.insert(file.to_string());
            self.members.insert(file.to_string());
        } else if known == Known::Product {
            self.products.insert(file.to_string());
        }
        known
    }
}
