use super::{denied_now::denied_now, git_view::RepositoryGitView, Evaluator};
use cjin_rows::{written_name, GitListing, GitView, LIST, UNREADABLE};
use read_regular::PathShape;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, MAIN_SEPARATOR};

impl GitView for RepositoryGitView<'_> {
    fn names(&self, folder: &Path) -> Result<GitListing, String> {
        let evaluator = self
            .evaluator
            .get_or_init(|| {
                self.repository
                    .files(&self.top)
                    .map(|files| {
                        let private = self.private.as_deref().map(plain_path::plain);
                        let visible = files.visible.iter().filter(|path| {
                            !private
                                .as_ref()
                                .is_some_and(|dir| self.top.join(path).starts_with(dir))
                        });
                        let tree = cjin_tree::CommitTree::from_paths(visible);
                        let live = Evaluator::with_visible(&self.top, tree, &files.tracked);
                        match private {
                            Some(state) => live.excluding(state),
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
        if denied_now(LIST, &folder) {
            return Err(UNREADABLE.to_owned());
        }
        if read_regular::shape(&folder) == PathShape::Absent {
            return Ok(GitListing::Absent);
        }
        let kept = RefCell::new(BTreeSet::new());
        if let Some(tree) = &evaluator.visible {
            tree.list(written_name(&rel), |child, is_folder| {
                let passed_over = evaluator.passes_over(child, is_folder);
                if !passed_over {
                    let name = child.rsplit_once('/').map_or(child, |(_, name)| name);
                    kept.borrow_mut().insert(name.to_owned());
                }
                passed_over
            });
        }
        Ok(GitListing::Names(kept.into_inner()))
    }
}
