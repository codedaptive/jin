use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CommandInput {
    Covered(String),
    Outside { entry: String, full: PathBuf },
}
