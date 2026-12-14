//! Plan and execute a proof.
mod feedback_of;
mod finish;
mod jobs;
mod prove;
mod prove_args;
use cjin_plan::plan;
pub(crate) use prove::prove;
pub(crate) use prove_args::ProveArgs;
