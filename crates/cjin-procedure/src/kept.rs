use std::collections::BTreeSet;

#[derive(Default)]
pub(crate) struct Kept {
    pub held: BTreeSet<String>,
    pub written: BTreeSet<String>,
}
