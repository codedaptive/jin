use crate::prove::Run;
use crate::select::Selection;
use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_rows::Row;

impl Run<'_> {
    pub(crate) fn list(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<(), String> {
        let configs = self.listing_configs(selections, report)?;
        if configs.is_empty() {
            return Ok(());
        }
        let world = self.world;
        let runners = world.runners;
        let current = |row: &Row| world.rows.current(row);
        let scope = &self.scope;
        let picked = |test: &str| {
            let file = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)).map(|case| case.file());
            selections.iter().any(|(id, level, selection)| {
                selection.ids.contains_key(test) || file.as_ref().is_some_and(|file| {
                    selection.files.contains_key(file) || selection.all.is_some() && scope.owns(id, level, file)
                })
            })
        };
        let (mut tests, _, ignored, refused) = cjin_discovery::discover_picked(
            &configs, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, world.store, &picked,
        )?;
        self.record_refused(&configs, refused, report)?;
        self.ignored.extend(ignored.iter().cloned());
        if self.ask.include_ignored {
            tests.extend(ignored.iter().filter_map(|test| configs.iter().find_map(|runner| TestCase::parse(test, runner))));
        }
        for runner in &configs {
            for root in &runner.roots {
                self.listed.entry(format!("{}:{}", runner.name, root.path)).or_default();
            }
        }
        self.place_cases(&configs, tests, report)
    }
}
