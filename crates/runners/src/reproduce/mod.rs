//! Reproduce (spec s14): a check run again at a named commit, in a clean checkout made in a scratch folder, with a
//! short list of inherited variables and a scratch home, and the folder removed afterwards.

#[cfg(unix)]
mod commit_arg;
#[cfg(unix)]
#[allow(clippy::module_inception)] // the file is named after its one symbol, `reproduce`, as each file here is
mod reproduce;
#[cfg(unix)]
mod reproduce_env;
#[cfg(unix)]
mod scratch_checkout;
#[cfg(unix)]
mod scratch_checkout_drop;

#[cfg(all(test, unix))]
mod commit_arg_tests;
#[cfg(all(test, unix))]
mod reproduce_env_tests;

#[cfg(unix)]
pub use reproduce::reproduce;
