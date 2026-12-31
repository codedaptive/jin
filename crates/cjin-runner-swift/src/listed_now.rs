use crate::Swift;
use std::path::Path;

impl Swift<'_> {
    pub(crate) fn listed_now(&self, swift: &str, scratch: &Path, root: &str) -> Result<String, cjin_runner::StepFault> {
        cjin_runner::run_listing(&cjin_runner::cmd(
            swift,
            &["test", "list", "--skip-build", "--scratch-path", &scratch.to_string_lossy(), "--cache-path", &self.package_cache()],
            &self.ctx.evaluator.top().join(root), &[],
        ), "listing-timeout", &self.bound_faults, root)
    }
}
