//! `cjin prove`: the one procedure, wired to this repository.
mod feedback_of;
mod finish;
mod prove;
mod prove_args;
pub(crate) use prove::prove;
pub(crate) use prove_args::ProveArgs;
