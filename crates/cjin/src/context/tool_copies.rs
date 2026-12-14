//! Jin's traceable copies of the programs tests run (spec section 8).

use std::path::{Path, PathBuf};

/// Homebrew's builds that stand in for macOS's protected programs, by the name a test runs them under.
const HOMEBREW: &str = "/opt/homebrew";

/// On macOS, `<state>/tools`: links named for protected programs (`sh`, `bash`, `git`, and every GNU coreutils
/// program under its plain name) to Homebrew's builds, which the tracer can load into. The folder goes first on
/// each test's `PATH`, and the tracer runs a link in place of `/bin/<name>` (and of a script's `#!` program). None
/// on other systems. The tracer fills the same folder on demand for hardened programs, even without Homebrew.
pub(crate) fn tool_copies(state: &Path) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let bash = Path::new(HOMEBREW).join("bin/bash");
    let dir = state.join("tools");
    std::fs::create_dir_all(&dir).ok()?;
    let dir = dir.canonicalize().ok()?;
    if !bash.is_file() {
        return Some(dir);
    }
    let mut links: Vec<(String, PathBuf)> = vec![("sh".into(), bash.clone()), ("bash".into(), bash)];
    let git = Path::new(HOMEBREW).join("bin/git");
    if git.is_file() {
        links.push(("git".into(), git));
    }
    let gnubin = Path::new(HOMEBREW).join("opt/coreutils/libexec/gnubin");
    for entry in std::fs::read_dir(&gnubin).into_iter().flatten().flatten() {
        links.push((entry.file_name().to_string_lossy().into_owned(), entry.path()));
    }
    for (name, target) in links {
        let link = dir.join(&name);
        if std::fs::read_link(&link).ok().as_deref() != Some(target.as_path()) {
            let _ = std::fs::remove_file(&link);
            #[cfg(unix)]
            let _ = std::os::unix::fs::symlink(&target, &link);
        }
    }
    Some(dir)
}
