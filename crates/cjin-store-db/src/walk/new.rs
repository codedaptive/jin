use super::Walk;
use crate::calls::live_holders::LiveHolders;
use cjin_store::{known_commit, Live};
use std::time::SystemTime;

impl Walk {
    pub(crate) fn new(live: &Live, started: Option<i64>, kinds: cjin_store::RunnerKinds) -> Self {
        let now = SystemTime::now();
        Self {
            build_cutoff: cjin_store::build_times(now),
            hold_cutoff: cjin_store::hold_times(now).1,
            holders: LiveHolders {
                folders: live.folders.iter().map(|p| p.to_string_lossy().into_owned()).collect(),
                commits: live.commits.iter().filter_map(|c| known_commit(Some(c))).map(str::to_owned).collect(),
                ..LiveHolders::default()
            },
            started,
            kinds,
            ..Self::default()
        }
    }
}
