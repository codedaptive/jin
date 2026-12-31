use super::Evaluator;
use read_regular::{shape, PathShape};

impl Evaluator {
    pub(super) fn path_passed_over(&self, rel: &str) -> bool {
        let rel = rel.trim_end_matches('/');
        for (end, _) in rel.match_indices('/') {
            if self.passes_over(&rel[..end], true) {
                return true;
            }
        }
        self.passes_over(rel, shape(&self.top.join(rel)) == PathShape::Directory)
    }
}

#[cfg(test)]
#[path = "path_passed_over_tests.rs"]
mod path_passed_over_tests;
