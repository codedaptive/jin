use crate::{Package, Target};
use cjin_cases::path_within;

impl Package {
    pub(crate) fn tests_in(&self, root: &str) -> Vec<Target> {
        self.targets.iter()
            .filter(|t| t.test && (path_within(root, &t.folder) || path_within(&t.folder, root)))
            .cloned().collect()
    }
}
