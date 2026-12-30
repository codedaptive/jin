use super::{child_rel::child_rel, git_view::RepositoryGitView, list_state::members, Evaluator};
use cjin_rows::{GitView, ABSENT, UNREADABLE};
use read_regular::PathShape;
use std::collections::BTreeSet;
use std::path::{Path, MAIN_SEPARATOR};

impl GitView for RepositoryGitView<'_> {
    fn names(&self, folder: &Path) -> Result<BTreeSet<String>, String> {
        let evaluator = self
            .evaluator
            .get_or_init(|| {
                self.repository
                    .files(&self.top)
                    .map(|files| {
                        let live = Evaluator { tracked: files.tracked, ..Evaluator::new(&self.top) };
                        match &self.private {
                            Some(state) => live.excluding(state.clone()),
                            None => live,
                        }
                    })
                    .map_err(|fault| fault.message().to_owned())
            })
            .as_ref()
            .map_err(Clone::clone)?;
        let folder = plain_path::plain(folder);
        let rel = folder
            .strip_prefix(&self.top)
            .map_err(|_| UNREADABLE.to_owned())?
            .to_string_lossy()
            .replace(MAIN_SEPARATOR, "/");
        let mut names = match members(&folder) {
            Err(state) if state == ABSENT => return Ok(BTreeSet::new()),
            listed => listed?,
        };
        names.retain(|name| {
            let directory = read_regular::shape(&folder.join(name)) == PathShape::Directory;
            !evaluator.passes_over(&child_rel(&rel, name), directory)
        });
        Ok(names)
    }
}
