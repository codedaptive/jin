//! `rustup_homes`: the `RUSTUP_HOME` and `CARGO_HOME` a reproduce run and its version probes are given.
//!
//! procio's scratch home hides the real `HOME/.rustup` and `HOME/.cargo`, so a rustup proxy on `PATH` (`cargo`,
//! `rustc`) could not find its toolchains. Naming both homes outright lets the run find the same toolchains Jin's
//! own environment would.
//!
//! Pure: the caller gives the lookup, the home and the directory test. Sibling unit tests in
//! `rustup_homes_tests.rs`; the reproduce run's use of it is proved by `tests/reproduce_rustup/main.rs`.

use std::ffi::OsString;
use std::path::Path;

/// For `RUSTUP_HOME`, then `CARGO_HOME`: the value `lookup` gives for the name, as given; when it gives none and
/// `home` holds that tool's folder (`.rustup`, `.cargo`) and `is_dir` says it is a directory, that folder's path;
/// otherwise no pair.
pub(crate) fn rustup_homes(
    lookup: &dyn Fn(&str) -> Option<OsString>,
    home: Option<&Path>,
    is_dir: &dyn Fn(&Path) -> bool,
) -> Vec<(OsString, OsString)> {
    [("RUSTUP_HOME", ".rustup"), ("CARGO_HOME", ".cargo")]
        .into_iter()
        .filter_map(|(name, folder)| {
            let value = lookup(name).or_else(|| {
                home.map(|home| home.join(folder)).filter(|path| is_dir(path)).map(|path| path.into_os_string())
            })?;
            Some((OsString::from(name), value))
        })
        .collect()
}
