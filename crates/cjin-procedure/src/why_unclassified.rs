use crate::builds_from_once::BuildsFromOnce;
use crate::listed_in::listed_in;
use crate::prove::Run;
use crate::runner_path::runner_path;
use crate::selection::Selection;
use crate::why_picked::why_picked;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn why_unclassified(&self, once: &BuildsFromOnce, id: &str, level: &str, case: &TestCase, picked: &Selection) -> Vec<String> {
        let file = case.file();
        if self.scope.states.file(&file) != cjin_rows::ABSENT {
            let owned = self.scope.owns(id, level, &file) || self.scope.owns_product(id, level, &file)
                || self.scope.runs_undeclared(id, level, &file);
            return why_picked(picked, &[], owned, &case.id, &file, None);
        }
        let owned = self.scope.owns(id, level, &format!("{}/", file.trim_end_matches('/'))) || self.scope.owns_product(id, level, &file);
        let targets = self.listed.keys().filter_map(|source| runner_path(source, &case.runner));
        let root = listed_in(case, targets).filter(|_| owned).map(|root| [root.to_string()]);
        let inside = |file: &str| root.as_ref().is_some_and(|root| self.target_may_contain(once, case, root, file));
        let target = root.as_ref().map(|root| {
            (format!("a file its test target under {} may be built from changed or was reached; the listing stopped before Jin placed this test in a file", root[0]), &inside as &dyn Fn(&str) -> bool)
        });
        why_picked(picked, self.changed_files(id, level), owned, &case.id, &file, target)
    }
}
