//! pinning_for: the files a check's runner adds to what it covers.
use checks::Check;

/// The files that pin the toolchain of `check`'s runner, which its covered code includes whatever it declares:
/// the cargo runner's pinning files for runner `cargo`, none for any other runner or none.
pub fn pinning_for(check: &Check) -> Vec<String> {
    match check.runner.as_deref() {
        Some("cargo") => runners::cargo::pinning_files().iter().map(|path| path.to_string()).collect(),
        _ => Vec::new(),
    }
}
