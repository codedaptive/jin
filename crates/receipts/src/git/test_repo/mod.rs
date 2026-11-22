//! Test support for the integration tests of the git layer, entries, proof and signature: a throwaway repository and
//! git run on it through procio, with no system or user configuration and a fixed author.

mod git;
mod repo_with;
mod write;

pub(crate) use git::git;
pub(crate) use repo_with::repo_with;
pub(crate) use write::write;
