//! Jin's traceable copies of the programs tests run (spec section 8).

use std::path::{Path, PathBuf};

use cjin_execution::homebrew;

/// On macOS, `<state>/tools`: links named for protected programs (`sh`, `bash`, `git`, and every GNU coreutils
/// program under its plain name) to Homebrew's builds, which the tracer can load into. The folder goes first on
/// each test's `PATH`, and the tracer runs a link in place of `/bin/<name>` (and of a script's `#!` program). None
/// on other systems. The tracer fills the same folder on demand for hardened programs, even without Homebrew.
pub(crate) fn tool_copies(state: &Path) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let dir = state.join("tools");
    std::fs::create_dir_all(&dir).ok()?;
    let dir = dir.canonicalize().ok()?;
    for name in homebrew::RETIRED {
        let link = dir.join(name);
        if link.is_symlink() {
            std::fs::remove_file(link).ok()?;
        }
    }
    for (name, target) in homebrew::links(Path::new(homebrew::PREFIX)) {
        let link = dir.join(&name);
        if std::fs::read_link(&link).ok().as_deref() != Some(target.as_path()) {
            let _ = std::fs::remove_file(&link);
            #[cfg(unix)]
            let _ = std::os::unix::fs::symlink(&target, &link);
        }
    }
    Some(dir)
}
