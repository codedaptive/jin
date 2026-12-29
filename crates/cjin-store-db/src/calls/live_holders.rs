use std::collections::BTreeSet;

#[derive(Default)]
pub(crate) struct LiveHolders {
    pub(crate) folders: BTreeSet<String>,
    pub(crate) commits: BTreeSet<String>,
    pub(crate) calls: BTreeSet<String>,
}
