use std::collections::BTreeSet;

#[derive(Default)]
pub(crate) struct Kept {
    pub commit: Option<String>,
    pub held: BTreeSet<String>,
    pub written: BTreeSet<String>,
}
