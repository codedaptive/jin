use crate::builds_from_once::BuildsFromOnce;
use crate::prove::Run;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn changed_first_ids(
        &self, to_run: &[(TestCase, Vec<String>)], files: &BTreeMap<String, String>, changed: &[String],
    ) -> BTreeSet<String> {
        let once = BuildsFromOnce::new(self.world.config, self.world.runners);
        let held: BTreeSet<&String> = to_run.iter().filter_map(|(case, _)| {
            let file = files.get(&case.id)?;
            changed.iter().any(|path| path == file || (file.ends_with('/')
                && self.target_contains(&once, case, &[file.trim_end_matches('/').to_owned()], path))).then_some(file)
        }).collect();
        to_run.iter()
            .filter(|(case, _)| files.get(&case.id).is_some_and(|file| held.contains(file)))
            .map(|(case, _)| case.id.clone()).collect()
    }
}
