use super::{outside_names::outside_names, reached::Reached, Evaluator};
use cjin_rows::RowSource;
use std::path::Path;

impl Evaluator {
    pub(super) fn outside_walk(&self, dir: &Path) -> (String, Vec<Reached>) {
        outside_names(dir, &|rel| RowSource::private(self, &dir.join(rel)))
    }
}
