use crate::builds_from_once::BuildsFromOnce;
use crate::cases::Listed;
use crate::listed_reasons::listed_reasons;
use crate::prove::Run;
use crate::selection::Selection;

impl Run<'_> {
    pub(crate) fn why_listed(&self, once: &BuildsFromOnce, id: &str, level: &str, listed: &Listed, picked: &Selection) -> Vec<String> {
        listed_reasons(listed, picked, self.changed_files(id, level), true, &|folder, file| self.target_contains(once, &listed.case, folder, file))
    }
}
