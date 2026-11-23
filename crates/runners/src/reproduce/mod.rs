//! Reproduce (spec s14): a check run again at a named commit, in a clean checkout made in a scratch folder, with a
//! short list of inherited variables and a scratch home, and the folder removed afterwards; for a measure, also the
//! numbers it printed (spec s15).

#[cfg(unix)]
mod checkout_at;
#[cfg(unix)]
mod commit_arg;
#[cfg(unix)]
mod kept_inherited;
#[cfg(unix)]
mod not_run;
#[cfg(unix)]
mod reproduce_env;
#[cfg(unix)]
mod reproduce_measure_and_versions;
#[cfg(unix)]
mod scratch_checkout;
#[cfg(unix)]
mod scratch_checkout_drop;

#[cfg(all(test, unix))]
mod commit_arg_tests;
#[cfg(all(test, unix))]
mod kept_inherited_tests;
#[cfg(all(test, unix))]
mod reproduce_env_tests;

#[cfg(unix)]
pub use reproduce_measure_and_versions::reproduce_measure_and_versions;
