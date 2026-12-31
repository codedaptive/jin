use super::{has_tracked::has_tracked, set_aside::set_aside, Evaluator};

impl Evaluator {
    pub(super) fn passes_over(&self, rel: &str, folder: bool) -> bool {
        cjin_tree::passed_over(
            rel,
            folder,
            |r| self.private.as_ref().is_some_and(|dir| self.top.join(r).starts_with(dir)),
            |r| self.commit.is_none() && set_aside(r, &self.tracked),
            |r| self.commit.is_some() || has_tracked(r, &self.tracked),
        )
    }
}

#[cfg(test)]
#[path = "passes_over_tests.rs"]
mod passes_over_tests;
