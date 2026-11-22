//! pinning_for: the files a check's runner adds to what it covers.
use checks::Check;

/// The files that pin the toolchain of `check`'s registered runner (`runners::pinning_files_for`), which its
/// covered code includes whatever it declares; none for a runner it does not know or none.
pub fn pinning_for(check: &Check) -> Vec<String> {
    runners::pinning_files_for(check.runner.as_deref()).iter().map(|path| path.to_string()).collect()
}
