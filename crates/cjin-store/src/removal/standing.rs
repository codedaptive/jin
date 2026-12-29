use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub struct Standing<'a> {
    pub held: &'a BTreeSet<String>,
    pub live: &'a BTreeSet<String>,
    pub open: &'a BTreeSet<String>,
}
