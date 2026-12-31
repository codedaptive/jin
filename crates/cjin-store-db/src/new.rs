use super::prune_step::Walk;
use cjin_store::Live;

impl Walk {
    pub(super) fn new(live: &Live) -> Self {
        Self {
            folders: live.folders.iter().map(|p| p.to_string_lossy().into_owned()).collect(),
            commits: live.commits.iter().cloned().collect(),
            ..Self::default()
        }
    }
}
