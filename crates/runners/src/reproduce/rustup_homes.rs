//! `rustup_homes`: the `RUSTUP_HOME` and `CARGO_HOME` a reproduce run and its version probes are given.
//!
//! procio's scratch home hides the real `HOME/.rustup`, so a rustup proxy on `PATH` (`cargo`, `rustc`) could not
//! find its toolchains: naming `RUSTUP_HOME` outright lets the run find the same toolchains Jin's own environment
//! would. A derived `CARGO_HOME` is never the real home's `.cargo`, which can hold `credentials.toml`: it is the value
//! Jin's environment sets, else the folder the caller gives.
//!
//! Pure: the caller gives the lookup, the home, the directory test and the cargo home. Sibling unit tests in
//! `rustup_homes_tests.rs`; the reproduce run's use of it is proved by `tests/reproduce_rustup/main.rs`.

use std::ffi::OsString;
use std::path::Path;

/// For `RUSTUP_HOME`: the value `lookup` gives, as given; when it gives none and `home` holds a `.rustup` that
/// `is_dir` says is a directory, that folder's path; otherwise no pair. For `CARGO_HOME`, always a pair: the value
/// `lookup` gives, as given; when it gives none, `cargo_home` as given (not tested with `is_dir`). `home/.cargo` is
/// never used.
pub(crate) fn rustup_homes(
    lookup: &dyn Fn(&str) -> Option<OsString>,
    home: Option<&Path>,
    is_dir: &dyn Fn(&Path) -> bool,
    cargo_home: &Path,
) -> Vec<(OsString, OsString)> {
    let rustup = lookup("RUSTUP_HOME").or_else(|| {
        home.map(|home| home.join(".rustup")).filter(|path| is_dir(path)).map(|path| path.into_os_string())
    });
    let cargo = lookup("CARGO_HOME").unwrap_or_else(|| cargo_home.as_os_str().to_owned());
    rustup
        .map(|value| (OsString::from("RUSTUP_HOME"), value))
        .into_iter()
        .chain([(OsString::from("CARGO_HOME"), cargo)])
        .collect()
}
