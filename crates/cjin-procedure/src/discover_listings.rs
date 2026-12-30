use crate::prove::Run;
use crate::selection::Selection;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::Refused;
use cjin_rows::Row;
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn discover_listings(
        &self, configs: &[RunnerConfig], selections: &[(String, String, &Selection)],
    ) -> Result<(Vec<TestCase>, Vec<String>, Vec<String>, Refused), RunFault> {
        if configs.is_empty() {
            return Ok(Default::default());
        }
        let world = self.world;
        let runners = world.runners;
        let current = |row: &Row| world.rows.current(row);
        let picked = |test: &str| {
            if selections.iter().any(|(_, _, s)| s.ids.contains_key(test)) { return true; }
            world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner))
                .is_some_and(|case| self.picks_uncollected(selections, &case.file()))
        };
        Ok(cjin_discovery::discover_picked(
            configs, &world.config.runners, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, self.missing, &picked,
        ).inspect_err(|reason| {
            let _ = self.note_listing_drafts(configs, Err(reason));
        })?)
    }
}
