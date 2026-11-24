use super::git_env_sets::git_env_sets;
use super::GitEnvPolicy;

#[test]
fn both_policies_set_the_locale_no_prompt_and_no_optional_locks() {
    for policy in [GitEnvPolicy::Lifecycle, GitEnvPolicy::Hook] {
        assert_eq!(
            git_env_sets(policy),
            [("LC_ALL", "C"), ("GIT_TERMINAL_PROMPT", "0"), ("GIT_OPTIONAL_LOCKS", "0")],
            "{policy:?}"
        );
    }
}
