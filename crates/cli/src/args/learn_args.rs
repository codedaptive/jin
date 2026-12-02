/// `ccjin learn`'s options: the checks it selects and how it answers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LearnArgs {
    /// Check ids or paths named on the line; empty selects every check.
    pub selectors: Vec<String>,
    pub json: bool,
}
