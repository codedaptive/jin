//! Whether a second run agrees with a receipt or with a claim made somewhere else (spec s14): the verdict, each
//! number within the tolerance, and whether a receipt's commit can stand for the code that ran.

mod claim_agrees;
mod default_tolerance;
mod number_agrees;
mod ran_on_commit_code;
mod receipt_agrees;
mod reproducible_at_commit;
mod verdict_agrees;

pub use claim_agrees::claim_agrees;
pub use default_tolerance::DEFAULT_TOLERANCE;
pub use number_agrees::number_agrees;
pub use ran_on_commit_code::ran_on_commit_code;
pub use receipt_agrees::receipt_agrees;
pub use reproducible_at_commit::reproducible_at_commit;
pub use verdict_agrees::verdict_agrees;

#[cfg(test)]
mod claim_agrees_tests;
#[cfg(test)]
mod number_agrees_tests;
#[cfg(test)]
mod ran_on_commit_code_tests;
#[cfg(test)]
mod receipt_agrees_tests;
#[cfg(test)]
mod reproducible_at_commit_tests;
#[cfg(test)]
mod verdict_agrees_tests;
