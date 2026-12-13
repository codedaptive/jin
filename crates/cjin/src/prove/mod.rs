//! Plan and execute a proof.
mod feedback_of;
mod finish;
mod prove;
mod prove_args;
mod run_planned;
use cjin_plan::plan;
pub(crate) use prove::prove;
pub(crate) use prove_args::ProveArgs;
