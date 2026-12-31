use super::TestBuilds;
use crate::package_name::package_name;
use std::path::PathBuf;

impl TestBuilds {
    pub(super) fn cache(&self, root: &str) -> PathBuf {
        self.state.join("cache").join(package_name(root))
    }
}
