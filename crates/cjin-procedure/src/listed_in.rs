use crate::cases::id_path;
use crate::scope::within;
use cjin_cases::TestCase;

pub(crate) fn listed_in<'a>(case: &TestCase, targets: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let path = id_path(case);
    targets
        .filter(|target| within(&[target.to_string()], &path)
            || path.ends_with('/') && within(&[path.trim_end_matches('/').to_string()], target))
        .max_by_key(|target| target.len())
}
