//! `CleanRun`: how clean a logged run is.

use std::ffi::OsString;

/// How clean a logged run is (spec s14, the `reproduce` verb). The default is a run that inherits everything, as
/// `run_logged` does.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CleanRun {
    /// `None`: the program inherits the whole environment. `Some(list)`: the program keeps only the inherited
    /// variables named on the list; every other inherited variable is gone. procio adds no PATH, so a caller that
    /// runs a bare program name lists PATH. `cmd.env` is still applied after it.
    pub keep_env: Option<Vec<OsString>>,
    /// The program gets a new empty home folder, removed when the run returns whatever its outcome (see
    /// `run_clean`).
    pub scratch_home: bool,
}
