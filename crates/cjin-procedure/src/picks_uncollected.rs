use crate::prove::Run;
use crate::select::Selection;

impl Run<'_> {
    pub(crate) fn picks_uncollected(&self, selections: &[(String, String, &Selection)], path: &str) -> bool {
        selections.iter().any(|(id, level, selection)| {
            selection.files.contains_key(path) || selection.uncertain.contains_key(path)
                || selection.all.is_some() && (self.scope.owns(id, level, path) || self.scope.runs_undeclared(id, level, path))
        })
    }
}
