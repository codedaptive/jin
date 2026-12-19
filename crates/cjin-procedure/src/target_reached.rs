use crate::prove::Run;
use crate::select::Selection;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn target_reached(&self, id: &str, level: &str, case: &TestCase, file: &str, picked: &Selection) -> Option<String> {
        let folder = [file.trim_end_matches('/').to_string()];
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string()));
        let mut files = picked.files.keys().chain(picked.uncertain.keys()).chain(changed.into_iter().flat_map(|c| c.files.iter()));
        files.any(|f| self.target_contains(case, &folder, f)).then(|| format!("a file of its test target {} changed or was reached; Ting could not place it in a file", folder[0]))
    }
}
