use super::tally::Tally;
use crate::live_holders::LiveHolders;
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Walk {
    pub(super) build_times: (String, String),
    pub(super) hold_cutoff: String,
    pub(super) current: BTreeMap<(String, String), i64>,
    pub(super) holders: LiveHolders,
    pub(crate) tally: Tally,
    pub(super) started: Option<i64>,
}
