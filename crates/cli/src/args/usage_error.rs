/// A command line `tn` cannot act on: what is wrong, and the line to try instead.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsageError {
    pub what: String,
    pub fix: String,
}
