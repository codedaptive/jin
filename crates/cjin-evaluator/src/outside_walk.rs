use super::outside_names::outside_names;
use super::Evaluator;
use std::collections::BTreeSet;
use std::path::Path;

impl Evaluator {
    pub(super) fn outside_walk(&self, dir: &Path) -> String {
        outside_names(dir, &|rel, folder| {
            cjin_tree::passed_over(
                rel,
                folder,
                |r| self.private.as_ref().is_some_and(|p| dir.join(r).starts_with(p)),
                |r| super::set_aside::set_aside(r, &BTreeSet::new()),
                |_| false,
            )
        })
    }
}
