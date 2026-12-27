use crate::prove::Run;
use crate::selection::Selection;
use cjin_cases::TestCase;
use cjin_rows::{LIST, OUT, STAT, WT};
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
        let changed = self.scope.changed.get(&(id.to_owned(), level.to_owned()));
        let local = changed.into_iter().flat_map(|changed| changed.files.iter().chain(&changed.base))
            .map(String::as_str).filter(|file| *file != path).flat_map(|file| {
                let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
                [(WT, file), (STAT, file), (LIST, folder)]
            });
        let outside = changed.into_iter().flat_map(|changed| &changed.outside).map(|file| (OUT, file.as_str()));
        for (kind, name) in local.chain(outside) {
            let readers = self.world.store.readers(kind, name).map_err(|e| format!("4:{e}"))?;
            if readers.iter().any(|(test, _)| self.world.config.runners.iter()
                .find_map(|runner| TestCase::parse(test, runner)).is_some_and(|case| case.file() == path)) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
