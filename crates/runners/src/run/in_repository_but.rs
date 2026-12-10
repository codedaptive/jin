//! `in_repository_but`: the reason for a program in the repository that the run could not use.

/// `<program> is in the repository but <lack>`: the reason for a program in the repository names its path and whether
/// it is missing or cannot be executed (spec s9).
pub(crate) fn in_repository_but(program: &str, lack: &str) -> String {
    format!("{program} is in the repository but {lack}")
}
