use crate::cases::Listed;
use crate::listing_holds::listing_holds;
use crate::prove::Run;
use crate::runner_path::runner_path;
use cjin_cases::{path_within, RunnerConfig};

impl Run<'_> {
    pub(crate) fn reach_listed(&self, test: &str) -> Option<bool> {
        let places = |listed: &Listed| match &listed.holder {
            Some(holder) => holder == test,
            None => listed.file == test || listed.file.strip_suffix('/').is_some_and(|folder| path_within(folder, test)),
        };
        if self.listed.values().flatten().any(places)
            || self.scope.answering.values().any(|roles| roles.role_of(test).is_some()) {
            return Some(true);
        }
        if self.uncollected_files.contains(test) || self.unreadable_files.contains(test) {
            return None;
        }
        let answered = |runner: &RunnerConfig| self.listed.keys().filter(|source| !self.failed.contains(*source))
            .chain(self.scope.answering.keys())
            .filter_map(|source| runner_path(source, &runner.name))
            .any(|target| listing_holds(runner, target, test));
        self.world.config.runners.iter().filter(|runner| runner.lists(test)).all(answered).then_some(false)
    }
}
