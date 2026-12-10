//! run_main: one call of `ccjin` with MOOT-aware mode unable to find MOOT, from its arguments to what it prints, logs
//! and exits with.
use crate::moot::MootEnv;
use crate::run_main_env;
use crate::seam::Proving;
use std::io::Write;
use std::path::Path;

/// `run_main_env` with an empty caller's environment (`MootEnv::default()`): no PATH, so MOOT-aware mode finds no
/// `mootx01`, starts nothing and files nothing, whatever the config says.
// Each argument is a separate input the binary and the tests pass in; a struct would change every call site.
#[allow(clippy::too_many_arguments)]
pub fn run_main(
    args: &[String],
    world: &dyn Proving,
    folder: &Path,
    home: Option<&Path>,
    local_app_data: Option<&Path>,
    session: Option<&str>,
    now_unix: u64,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    run_main_env(args, world, folder, home, local_app_data, session, now_unix, &MootEnv::default(), out, err)
}
