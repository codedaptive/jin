use super::tally::Tally;
use crate::calls::live_holders::LiveHolders;
use crate::calls::unmet::Unmet;
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Walk {
    pub(super) kinds: cjin_store::RunnerKinds,
    pub(super) build_times: (String, String),
    pub(super) hold_cutoff: String,
    pub(super) current: BTreeMap<(String, String), i64>,
    pub(super) holders: LiveHolders,
    pub(crate) tally: Tally,
    pub(super) started: Option<i64>,
    pub(crate) unread: Vec<Unmet>,
}
