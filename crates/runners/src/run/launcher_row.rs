//! The launcher table's row for one launcher, as the launcher readers look it up.

use checks::{Launcher, LAUNCHERS};

/// The row of `checks::LAUNCHERS` whose `program` is the base name `program`, or None when the table has none. A
/// reader given None reads nothing: it gives None, so the check runs as written, unnarrowed.
pub(crate) fn launcher_row(program: &str) -> Option<&'static Launcher> {
    LAUNCHERS.iter().find(|row| row.program == program)
}
