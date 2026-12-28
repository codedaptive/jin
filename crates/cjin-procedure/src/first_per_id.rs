use crate::cases::Listed;
use std::collections::BTreeSet;

pub(crate) fn first_per_id<'a>(
    listed: impl IntoIterator<Item = &'a Listed>, keep: impl Fn(&Listed) -> bool,
) -> Vec<&'a Listed> {
    let mut seen = BTreeSet::new();
    listed.into_iter().filter(|&entry| keep(entry) && seen.insert(entry.case.id.as_str())).collect()
}
