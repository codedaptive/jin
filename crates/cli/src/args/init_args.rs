/// `ccjin init`'s options.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InitArgs {
    pub json: bool,
    /// `--no-learn`: init makes no learning runs.
    pub no_learn: bool,
}
