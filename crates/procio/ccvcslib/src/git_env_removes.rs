//! Whether a git call under a `GitEnvPolicy` removes one inherited environment variable.

use super::GitEnvPolicy;

/// Variables that make git use a repository, index, object store or discovery rule other than the one its
/// working directory leads to, config injected for one invocation rather than read from a config file, and
/// `GIT_LITERAL_PATHSPECS`, which would make git read the `:/` pathspec `tracked_entries` passes as a file name.
const LIFECYCLE_REMOVED: [&str; 13] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_CEILING_DIRECTORIES",
    "GIT_DISCOVERY_ACROSS_FILESYSTEM",
    "GIT_NAMESPACE",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG",
    "GIT_LITERAL_PATHSPECS",
];

/// The one `GIT_*` variable the hook keeps: where git finds its helper programs.
const HOOK_KEPT: &str = "GIT_EXEC_PATH";

/// True when a git call under `policy` removes the variable `name` from its environment. Lifecycle compares
/// names exactly except on Windows, where environment names are case-insensitive; Hook always compares the
/// upper-cased name, as the fork's hook does.
pub fn git_env_removes(policy: GitEnvPolicy, name: &str) -> bool {
    match policy {
        GitEnvPolicy::Hook => {
            let upper = name.to_ascii_uppercase();
            upper.starts_with("GIT_") && upper != HOOK_KEPT
        }
        GitEnvPolicy::Lifecycle => {
            let name = if cfg!(windows) {
                name.to_ascii_uppercase()
            } else {
                name.to_string()
            };
            LIFECYCLE_REMOVED.contains(&name.as_str()) || is_config_pair(&name)
        }
    }
}

/// `GIT_CONFIG_KEY_<n>` or `GIT_CONFIG_VALUE_<n>`: one injected config pair (digits only after the prefix).
fn is_config_pair(name: &str) -> bool {
    let rest = name
        .strip_prefix("GIT_CONFIG_KEY_")
        .or_else(|| name.strip_prefix("GIT_CONFIG_VALUE_"));
    matches!(rest, Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
