use super::{outside_names::outside_names, reached::Reached, Evaluator};
use std::path::Path;

impl Evaluator {
    pub(super) fn outside_walk(&self, dir: &Path) -> (String, Vec<Reached>) {
        outside_names(dir, &|rel| self.private.as_ref().is_some_and(|p| dir.join(rel).starts_with(p)))
    }
}
