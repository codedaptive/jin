use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunLogProblem {
    pub path: PathBuf,
    pub line: usize,
    pub text: String,
}
