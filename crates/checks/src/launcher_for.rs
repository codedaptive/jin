//! Finds one program's row in the launcher table.

use crate::{Launcher, LAUNCHERS};

/// The `LAUNCHERS` row whose program is exactly `program`, or `None` when no row's is. `program` is a base name:
/// stripping a path (`/usr/bin/poetry`) or a Windows extension is the caller's job, done by `program_base_name`, so
/// `poetry` finds poetry's row and `/usr/bin/poetry` finds none.
pub fn launcher_for(program: &str) -> Option<&'static Launcher> {
    LAUNCHERS.iter().find(|row| row.program == program)
}

#[cfg(test)]
#[path = "launcher_for_tests.rs"]
mod launcher_for_tests;
