use super::{git_env_removes, GitEnvPolicy};

#[test]
fn lifecycle_removes_the_repository_redirects_config_injections_prefix_and_pathspec_controls() {
    for name in [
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
        "GIT_CONFIG_KEY_0",
        "GIT_CONFIG_VALUE_12",
        "GIT_PREFIX",
        "GIT_LITERAL_PATHSPECS",
        "GIT_GLOB_PATHSPECS",
        "GIT_NOGLOB_PATHSPECS",
        "GIT_ICASE_PATHSPECS",
    ] {
        assert!(git_env_removes(GitEnvPolicy::Lifecycle, name), "{name}");
    }
}

#[test]
fn lifecycle_keeps_the_users_own_config_files_and_unrelated_variables() {
    for name in [
        "GIT_CONFIG_GLOBAL",
        "GIT_CONFIG_SYSTEM",
        "GIT_CONFIG_NOSYSTEM",
        "GIT_EXEC_PATH",
        "GIT_AUTHOR_NAME",
        "GIT_CONFIG_KEY_",
        "GIT_CONFIG_KEY_x",
        "HOME",
        "PATH",
    ] {
        assert!(!git_env_removes(GitEnvPolicy::Lifecycle, name), "{name}");
    }
}

#[test]
fn hook_removes_every_git_variable_but_the_exec_path() {
    for name in [
        "GIT_DIR",
        "GIT_CEILING_DIRECTORIES",
        "GIT_CONFIG_GLOBAL",
        "GIT_AUTHOR_NAME",
        "git_dir",
        "Git_Config_Count",
        "GIT_PREFIX",
        "GIT_GLOB_PATHSPECS",
        "GIT_NOGLOB_PATHSPECS",
        "GIT_ICASE_PATHSPECS",
    ] {
        assert!(git_env_removes(GitEnvPolicy::Hook, name), "{name}");
    }
    for name in ["GIT_EXEC_PATH", "git_exec_path", "HOME", "PATH", "XGIT_DIR"] {
        assert!(!git_env_removes(GitEnvPolicy::Hook, name), "{name}");
    }
}
