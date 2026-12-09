//! CheckFileOutcome: what `ccjin init` did about the jin.toml at the repository's top.

/// What `ccjin init` did about the jin.toml at the repository's top.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckFileOutcome {
    /// ccjin wrote the proposal: the shapes it was proposed from, its check ids in file order, and init's notes on
    /// the checks it wrote, in check order (a path the learning run read that `also` cannot hold, or why a check is
    /// written as drafted).
    Written { shapes: Vec<checks::Shape>, ids: Vec<String>, notes: Vec<String> },
    /// A jin.toml was already at the top, or appeared before ccjin wrote its proposal; ccjin wrote nothing. `tracked`
    /// is whether git tracks it (false for one that appeared meanwhile).
    Kept { tracked: bool },
    /// The checks crate found no shape it proposes checks for; `why` is its `Proposal::NoShape` text verbatim.
    NoShape { why: String },
}
