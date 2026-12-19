use std::collections::BTreeSet;

pub(crate) fn split_uses(reach: cjin_ting::Reach) -> (BTreeSet<String>, BTreeSet<String>) {
    let sure = reach.tests.into_keys().filter(|file| !reach.uncertain.contains(file)).collect();
    (sure, reach.uncertain)
}
