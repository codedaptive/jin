use super::Evaluator;
use cjin_repo::Repository;
use std::path::PathBuf;
use std::sync::OnceLock;

pub struct RepositoryGitView<'a> {
    pub(super) top: PathBuf,
    pub(super) repository: &'a (dyn Repository + Sync),
    pub(super) private: Option<PathBuf>,
    pub(super) evaluator: OnceLock<Result<Evaluator, String>>,
}
