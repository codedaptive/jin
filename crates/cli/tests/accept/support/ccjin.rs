use std::path::Path;
use std::time::Duration;

use super::{spawn_ccjin, wait_ran, Ran, World};

/// The longest a case waits for one ccjin call. A backstop only, so a case never holds the drive forever: it sits
/// well past the inner ccjin's own hang stop (600 s silent and idle, then 15 s grace) and a cold build at heavy
/// machine load, so a run that is still working ends on its own and is never cut by it.
pub(super) const CCJIN_LIMIT: Duration = Duration::from_secs(1800);

/// Runs the built ccjin with `args` in `dir` and waits for it (killed past CCJIN_LIMIT, 30 minutes, code None).
pub fn ccjin(w: &World, dir: &Path, args: &[&str]) -> Ran {
    wait_ran(spawn_ccjin(w, dir, args), CCJIN_LIMIT)
}
