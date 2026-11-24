use crate::{GitEnvPolicy, GitVcs};

#[test]
fn unit_a_defaults_to_lifecycle_policy() {
    assert_eq!(GitVcs::default().policy, GitEnvPolicy::Lifecycle);
}
