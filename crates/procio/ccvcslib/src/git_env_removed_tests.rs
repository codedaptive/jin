use crate::{git_env_removed, GitEnvPolicy};
use std::ffi::OsString;

fn names(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

#[test]
fn unit_e1_keeps_the_removed_names_in_the_order_given() {
    let given = ["PATH", "GIT_DIR", "GIT_AUTHOR_NAME", "GIT_CONFIG_KEY_0", "GIT_EXEC_PATH", "GIT_INDEX_FILE"];
    let rows: [(GitEnvPolicy, &[&str], &[&str]); 4] = [
        (GitEnvPolicy::Lifecycle, &given, &["GIT_DIR", "GIT_CONFIG_KEY_0", "GIT_INDEX_FILE"]),
        (GitEnvPolicy::Hook, &given, &["GIT_DIR", "GIT_AUTHOR_NAME", "GIT_CONFIG_KEY_0", "GIT_INDEX_FILE"]),
        (GitEnvPolicy::Lifecycle, &[], &[]),
        (GitEnvPolicy::Hook, &[], &[]),
    ];
    for (policy, given, removed) in rows {
        assert_eq!(git_env_removed(policy, names(given)), names(removed), "{policy:?} {given:?}");
    }
}

#[cfg(unix)]
#[test]
fn unit_e1_skips_a_name_that_is_not_utf8() {
    use std::os::unix::ffi::OsStringExt;
    let odd = OsString::from_vec(b"GIT_DIR\xff".to_vec());
    for policy in [GitEnvPolicy::Lifecycle, GitEnvPolicy::Hook] {
        assert_eq!(git_env_removed(policy, [odd.clone(), OsString::from("GIT_DIR")]), names(&["GIT_DIR"]), "{policy:?}");
    }
}
