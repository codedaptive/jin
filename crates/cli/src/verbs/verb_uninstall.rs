//! verb_uninstall: `ccjin uninstall` on the machine running it.
//!
//! No sibling ZUT: reads the real environment (HOME, PATH, the running binary); the ZIT install_verb_tests.rs proves
//! install_answer/uninstall_answer and accept case 15 drives the binary.
use super::{usage_answer, Answer};
use crate::args::UninstallArgs;
use crate::install::{uninstall_answer, InstallHost};
use std::path::Path;

/// The uninstall answer for this machine, `folder` the working folder. A machine uninstall cannot read (HOME unset,
/// empty or relative; the running binary not found) is a usage answer, exit 2.
pub fn verb_uninstall(args: &UninstallArgs, folder: &Path) -> Answer {
    match InstallHost::real(folder) {
        Ok(host) => uninstall_answer(args, &host),
        Err(e) => usage_answer(&e, args.json),
    }
}
