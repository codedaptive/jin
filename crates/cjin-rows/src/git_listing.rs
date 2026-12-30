use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub enum GitListing {
    Absent,
    Names(BTreeSet<String>),
}
