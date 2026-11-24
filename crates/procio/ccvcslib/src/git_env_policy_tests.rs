use super::GitEnvPolicy;

#[test]
fn the_two_policies_are_distinct_values() {
    assert_ne!(GitEnvPolicy::Lifecycle, GitEnvPolicy::Hook);
    let copy = GitEnvPolicy::Hook;
    assert_eq!(copy, GitEnvPolicy::Hook);
}
