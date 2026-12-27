use super::{source_target::source_target, Cargo};
use cjin_runner::UncollectedBuild;

impl Cargo<'_> {
    pub(super) fn uncollected_built_from(&self, root: &str, source: &str, file: &str) -> UncollectedBuild {
        let Ok(targets) = self.package_targets(root) else { return UncollectedBuild::CannotTell };
        let Some((kind, target)) = source_target(&targets, self.ctx.evaluator.top(), source) else {
            return UncollectedBuild::CannotTell;
        };
        match self.built_from_target(root, kind, &target, file) {
            Some(true) => UncollectedBuild::BuiltFrom,
            Some(false) => UncollectedBuild::NotBuiltFrom,
            None => UncollectedBuild::CannotTell,
        }
    }
}
