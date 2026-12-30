use super::{outside_names::outside_names, reached::Reached, Evaluator};
use cjin_rows::RowSource;
use std::path::{Path, PathBuf};

pub(super) type OutsideWalk = (String, Vec<Reached>, Vec<(PathBuf, PathBuf)>);

impl Evaluator {
    pub(super) fn outside_walk(&self, dir: &Path) -> OutsideWalk {
        outside_names(dir, &|rel| RowSource::private(self, &dir.join(rel)))
    }
}
