//! `prove`: answer every test whose registration matches, run the rest within the limits (spec 6.2, 9).

mod answer;
mod deep;
mod feedback;
mod feedback_of;
mod limits;
mod plan;
mod prove;
mod prove_args;
mod report;
mod run_planned;
pub use answer::{answer_of, Answer};
pub use feedback::{feedback, Feedback, Looked};
pub use plan::plan;
pub use prove::prove;
pub use prove_args::ProveArgs;
