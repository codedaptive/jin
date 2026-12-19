use crate::cases::id_path;
use cjin_cases::TestCase;

pub(crate) fn unlisted<'a>(pending: &'a [(TestCase, Vec<String>)], bounded: &'a [String]) -> impl Iterator<Item = TestCase> + 'a {
    pending.iter().filter(|(case, _)| !bounded.iter().any(|source| {
        source.split_once(':').is_some_and(|(runner, root)| runner == case.runner && cjin_cases::path_within(root, &id_path(case)))
    })).map(|(case, _)| case.clone())
}
