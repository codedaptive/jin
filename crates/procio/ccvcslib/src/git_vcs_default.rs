//! `GitVcs`'s `Default`: the Lifecycle policy.

use super::{GitEnvPolicy, GitVcs};

impl Default for GitVcs {
    fn default() -> Self {
        GitVcs { policy: GitEnvPolicy::Lifecycle }
    }
}
