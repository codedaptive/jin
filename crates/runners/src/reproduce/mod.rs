//! Reproduce (spec s14): a check run again at a named commit, in a clean checkout made in a scratch folder, with a
//! short list of inherited variables and a scratch home, and the folder removed afterwards; for a measure, also the
//! numbers it printed (spec s15).

mod checkout_at;
mod commit_arg;
mod kept_inherited;
mod not_run;
mod offline_cold_cache;
mod reproduce_env;
mod reproduce_measure_and_versions;
mod reproduce_measure_and_versions_in;
mod reproduce_with_cargo_home;
mod rustup_homes;
mod scratch_checkout;
mod scratch_checkout_drop;

#[cfg(test)]
mod commit_arg_tests;
#[cfg(test)]
mod kept_inherited_tests;
#[cfg(test)]
mod offline_cold_cache_tests;
#[cfg(test)]
mod reproduce_env_tests;
#[cfg(test)]
mod rustup_homes_tests;

pub use reproduce_measure_and_versions::reproduce_measure_and_versions;
pub use reproduce_measure_and_versions_in::reproduce_measure_and_versions_in;
