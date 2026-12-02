use std::path::Path;
use std::time::Duration;

use super::{spawn_ccjin, wait_ran, Ran, World};

/// The longest a case waits for one ccjin call: a cold build and test of a small crate, with room to spare.
pub(super) const CCJIN_LIMIT: Duration = Duration::from_secs(300);

/// Runs the built ccjin with `args` in `dir` and waits for it (killed past five minutes, code None).
pub fn ccjin(w: &World, dir: &Path, args: &[&str]) -> Ran {
    wait_ran(spawn_ccjin(w, dir, args), CCJIN_LIMIT)
}
