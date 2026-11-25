//! `InstallHost::real`: the install host from the real environment, terminal and running binary.

use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};

use super::{InstallHost, PACKAGE_PREFIXES};
use crate::args::UsageError;

impl InstallHost {
    /// HOME, PATH, the running binary (links resolved, so the placed-binary and package-prefix tests see its real
    /// path), `cwd`, the package-manager prefixes, and interactive when stdin and stderr are both terminals: the
    /// harness picker reads its answer on stdin and asks on stderr. A `UsageError` when HOME is unset, empty or not
    /// absolute, or the running binary cannot be found; `host_from` decides.
    pub fn real(cwd: &Path) -> Result<InstallHost, UsageError> {
        host_from(
            std::env::var_os("HOME"),
            std::env::var_os("PATH"),
            std::env::current_exe().and_then(std::fs::canonicalize),
            cwd,
            io::stdin().is_terminal() && io::stderr().is_terminal(),
        )
    }
}

/// The host from the values `real` read. HOME unset or empty is checked first (install has nowhere to put anything),
/// then HOME not absolute (the install record holds paths under it, and its reader keeps absolute ones only), then
/// the binary's error. PATH is kept as read: `None` when unset, an empty value as `Some` of it.
pub(super) fn host_from(
    home: Option<OsString>,
    path_var: Option<OsString>,
    exe: io::Result<PathBuf>,
    cwd: &Path,
    interactive: bool,
) -> Result<InstallHost, UsageError> {
    let home = PathBuf::from(home.filter(|home| !home.is_empty()).ok_or_else(|| UsageError {
        what: "HOME is not set".to_string(),
        fix: "set HOME to your home folder, then run the command again".to_string(),
    })?);
    if !home.is_absolute() {
        return Err(UsageError {
            what: format!("HOME is not an absolute path: {}", home.display()),
            fix: "set HOME to the absolute path of your home folder, then run the command again".to_string(),
        });
    }
    let exe = exe.map_err(|e| UsageError {
        what: format!("cannot find the running binary: {e}"),
        fix: "run ccjin from its file (not through a deleted or moved path), then try again".to_string(),
    })?;
    Ok(InstallHost {
        home,
        path_var,
        exe,
        cwd: cwd.to_path_buf(),
        prefixes: PACKAGE_PREFIXES.iter().map(PathBuf::from).collect(),
        interactive,
    })
}
