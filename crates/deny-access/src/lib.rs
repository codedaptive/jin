mod deny;
mod deny_drop;
mod deny_file;
mod deny_folder;
mod deny_restore;
mod did_not_take;
mod finish;
mod kind;
mod probe_error;
mod refuse_link;
mod refused;
mod restore_error;
mod took;
mod took_from_probes;

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
use crate::unix as platform;
#[cfg(windows)]
use crate::windows as platform;

pub use deny::Deny;
pub use did_not_take::DidNotTake;
pub use restore_error::RestoreError;
pub use took::Took;

#[cfg(test)]
mod probe_error_tests;
#[cfg(test)]
mod took_from_probes_tests;
#[cfg(all(test, unix))]
mod unix_zit_tests;
#[cfg(all(test, windows))]
mod windows_zit_tests;
