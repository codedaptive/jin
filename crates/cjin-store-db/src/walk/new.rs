use super::Walk;
use cjin_store::Live;

impl Walk {
    pub(crate) fn new(live: &Live) -> Self {
        Self {
            build_times: cjin_store::build_times(std::time::SystemTime::now()),
            folders: live.folders.iter().map(|p| p.to_string_lossy().into_owned()).collect(),
            commits: live.commits.iter().cloned().collect(),
            ..Self::default()
        }
    }
}
