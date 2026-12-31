use std::collections::BTreeSet;

pub fn all_left_out(names: &[String], count: u64, left_out: &BTreeSet<String>) -> bool {
    !names.is_empty()
        && u64::try_from(names.iter().collect::<BTreeSet<_>>().len()).is_ok_and(|n| n >= count)
        && crate::not_left_out(names, left_out).is_empty()
}
