use crate::prove::Run;
use crate::selection::Selection;
use cjin_discovery::UncollectedFile;
use cjin_runner::UncollectedBuild;

impl Run<'_> {
    pub(crate) fn builds_from_changed(&self, selections: &[(String, String, &Selection)], file: &UncollectedFile) -> bool {
        let runner = self.world.runners.runner(&file.tool);
        selections.iter().any(|(id, level, _)| {
            let changed = self.scope.changed.get(&(id.to_owned(), level.to_owned()));
            let base = changed.into_iter().flat_map(|changed| changed.base.iter().chain(&changed.outside));
            self.changed_files(id, level).iter().chain(base).any(|changed| matches!(
                runner.uncollected_builds_from(&file.root, &file.path, changed),
                UncollectedBuild::BuiltFrom | UncollectedBuild::CannotTell
            ))
        })
    }
}
