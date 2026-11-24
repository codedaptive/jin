//! Whether a git call under a `GitEnvPolicy` removes one inherited environment variable.

use super::GitEnvPolicy;

/// The variables a Lifecycle call removes, by group:
/// - repository and store redirects (`GIT_DIR` to `GIT_ALTERNATE_OBJECT_DIRECTORIES`, `GIT_NAMESPACE`): they make
///   git use a repository, work tree, index, object store or ref namespace other than the one its working directory
///   leads to;
/// - discovery (`GIT_CEILING_DIRECTORIES`, `GIT_DISCOVERY_ACROSS_FILESYSTEM`): they change where git stops looking
///   for that repository;
/// - injected config (`GIT_CONFIG_PARAMETERS`, `GIT_CONFIG_COUNT`, and the numbered `GIT_CONFIG_KEY_<n>` and
///   `GIT_CONFIG_VALUE_<n>` pairs `is_config_pair` reads): config set for one invocation rather than read from a
///   config file;
/// - `GIT_CONFIG`: it names a config file git reads in place of the repository's own;
/// - `GIT_PREFIX`: git sets it in hooks and aliases, and it shifts the relative paths git is given;
/// - the four pathspec-reading variables (`GIT_LITERAL_PATHSPECS`, `GIT_GLOB_PATHSPECS`, `GIT_NOGLOB_PATHSPECS`,
///   `GIT_ICASE_PATHSPECS`): the `:/` pathspec `tracked_entries` passes and the literal names `track_paths` passes
///   must read as the crate means them, not as magic, globs or case-folded names.
///
/// It holds all twelve variables Temperare's procio `git_cmd` clears.
const LIFECYCLE_REMOVED: [&str; 17] = [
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
    "GIT_PREFIX",
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];

/// The one `GIT_*` variable the hook keeps: where git finds its helper programs.
const HOOK_KEPT: &str = "GIT_EXEC_PATH";

/// True when a git call under `policy` removes the variable `name` from its environment. Lifecycle compares
/// names exactly except on Windows, where environment names are case-insensitive; Hook always compares the
/// upper-cased name, as the fork's hook does, and so removes every Lifecycle name too.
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
