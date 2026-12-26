use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn unreadable_tests(
    db: &dyn cjin_store::Store,
    runners: &[cjin_cases::RunnerConfig],
    place: &dyn Fn(&str) -> Result<super::stored_placement::Placement, String>,
    known: &BTreeMap<String, (String, bool)>,
    path: &str,
) -> Result<BTreeSet<String>, String> {
    Ok(super::dependent_tests::dependent_tests(
        path,
        known,
        db.tests_for_paths(path, None)?,
        super::stored_held::stored_held(db, runners, place, path)?,
    ))
}
