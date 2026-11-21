use std::path::Path;
use std::time::Duration;

use super::{spawn_tn, wait_ran, Ran, World};

/// The longest a case waits for one tn call: a cold build and test of a small crate, with room to spare.
const TN_LIMIT: Duration = Duration::from_secs(300);

/// Runs the built tn with `args` in `dir` and waits for it (killed past five minutes, code None).
pub fn tn(w: &World, dir: &Path, args: &[&str]) -> Ran {
    wait_ran(spawn_tn(w, dir, args), TN_LIMIT)
}
