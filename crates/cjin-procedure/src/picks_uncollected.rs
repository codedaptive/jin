use crate::changed_readers::changed_readers;
use crate::prove::Run;
use crate::selection::Selection;
use cjin_cases::TestCase;
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn picks_uncollected(&self, selections: &[(String, String, &Selection)], path: &str) -> Result<bool, RunFault> {
        let covered = |id: &str, level: &str| self.scope.owns(id, level, path) || self.scope.runs_undeclared(id, level, path);
        if selections.iter().any(|(id, level, selection)| {
            selection.files.contains_key(path) || selection.uncertain.contains_key(path)
                || selection.all.is_some() && covered(id, level)
        }) {
            return Ok(true);
        }
        for (id, level, _) in selections {
            if (covered(id, level) || self.scope.owns_product(id, level, path)) && self.read_changed_input(id, level, path)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn read_changed_input(&self, id: &str, level: &str, path: &str) -> Result<bool, RunFault> {
        let Some(changed) = self.scope.changed.get(&(id.to_owned(), level.to_owned())) else {
            return Ok(false);
        };
        let files = changed.files.iter().chain(&changed.base).filter(|file| file.as_str() != path);
        for read in changed_readers(self.world, files, changed) {
            let (_, _, _, readers) = read?;
            if readers.iter().any(|(test, _)| self.world.config.runners.iter()
                .find_map(|runner| TestCase::parse(test, runner)).is_some_and(|case| case.file() == path)) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
