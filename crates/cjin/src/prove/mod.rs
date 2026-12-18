//! `cjin prove`: the one procedure, wired to this repository.
mod bound;
mod feedback_of;
mod finish;
mod prove;
mod prove_args;
#[cfg(test)]
mod prove_args_tests;
pub(crate) use prove::prove;
pub(crate) use prove_args::ProveArgs;
