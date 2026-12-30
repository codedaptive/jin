use super::{outside_names::outside_names, reached::Reached, Evaluator};
use std::path::{Path, PathBuf};

pub(super) type OutsideWalk = (String, Vec<Reached>, Vec<(PathBuf, PathBuf)>);

impl Evaluator {
    pub(super) fn outside_walk(&self, dir: &Path) -> OutsideWalk {
        outside_names(dir, &|rel| self.private.as_ref().is_some_and(|p| dir.join(rel).starts_with(p)))
    }
}
