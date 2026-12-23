use crate::{command, Swift};
use std::path::Path;

impl Swift<'_> {
    pub(crate) fn listed_now(&self, swift: &str, scratch: &Path, root: &str) -> Result<String, String> {
        command::run(swift, &["test", "list", "--skip-build", "--scratch-path", &scratch.to_string_lossy(), "--cache-path", &self.package_cache()],
            &self.ctx.evaluator.top().join(root), "listing-timeout")
    }
}
