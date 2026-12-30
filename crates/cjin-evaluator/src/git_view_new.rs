use super::git_view::RepositoryGitView;
use cjin_repo::Repository;
use std::path::Path;
use std::sync::OnceLock;

impl<'a> RepositoryGitView<'a> {
    pub fn new(top: &Path, repository: &'a (dyn Repository + Sync), private: Option<&Path>) -> Self {
        let private = private.map(Path::to_path_buf);
        Self { top: plain_path::plain(top), repository, private, evaluator: OnceLock::new() }
    }
}
