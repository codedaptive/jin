use crate::GitListing;
use std::path::Path;

pub trait GitView: Sync {
    fn names(&self, folder: &Path) -> Result<GitListing, String>;
}
