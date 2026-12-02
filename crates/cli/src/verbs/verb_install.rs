//! verb_install: `ccjin install` on the machine running it.
//!
//! No sibling ZUT: reads the real environment (HOME, PATH, the running binary); the ZIT install_verb_tests.rs proves
//! install_answer/uninstall_answer and accept case 15 drives the binary.
use super::{usage_answer, Answer};
use crate::args::InstallArgs;
use crate::install::{install_answer, pick_harnesses, Harness, InstallHost};
use std::io;
use std::path::Path;

/// The install answer for this machine, `folder` the working folder; at a terminal the harness picker asks on stderr
/// and reads its answer from stdin. A machine install cannot read (HOME unset, empty or relative; the running binary
/// not found) is a usage answer, exit 2.
pub fn verb_install(args: &InstallArgs, folder: &Path) -> Answer {
    match InstallHost::real(folder) {
        Ok(host) => install_answer(args, &host, &mut |detected: &[Harness]| {
            pick_harnesses(detected, &mut io::stdin().lock(), &mut io::stderr())
        }),
        Err(e) => usage_answer(&e, args.json),
    }
}
