use crate::clear_git_overrides;
use std::{ffi::OsStr, process::Command};

#[test]
fn clears_git_overrides_and_preserves_other_environment() {
    let cases = [
        ("GIT_DIR", false),
        ("GIT_WORK_TREE", false),
        ("GIT_COMMON_DIR", false),
        ("GIT_INDEX_FILE", false),
        ("GIT_OBJECT_DIRECTORY", false),
        ("GIT_ALTERNATE_OBJECT_DIRECTORIES", false),
        ("GIT_CEILING_DIRECTORIES", false),
        ("GIT_DISCOVERY_ACROSS_FILESYSTEM", false),
        ("GIT_NAMESPACE", false),
        ("GIT_PREFIX", false),
        ("GIT_LITERAL_PATHSPECS", false),
        ("GIT_GLOB_PATHSPECS", false),
        ("GIT_NOGLOB_PATHSPECS", false),
        ("GIT_ICASE_PATHSPECS", false),
        ("GIT_CONFIG", false),
        ("GIT_CONFIG_PARAMETERS", false),
        ("GIT_CONFIG_COUNT", false),
        ("GIT_CONFIG_KEY_0", false),
        ("GIT_CONFIG_VALUE_0", false),
        ("GIT_CONFIG_KEY_12", false),
        ("GIT_CONFIG_VALUE_12", false),
        ("GIT_CONFIG_GLOBAL", true),
        ("GIT_CONFIG_SYSTEM", true),
        ("GIT_CONFIG_NOSYSTEM", true),
        ("GIT_CONFIG_EXTRA", true),
        ("GIT_CONFIGURATION", true),
        ("GIT_CONFIG_COUNT_EXTRA", true),
        ("GIT_CONFIG_KEY_NAME", true),
        ("GIT_CONFIG_VALUE_OTHER", true),
        ("GIT_CONFIG_KEY_1_SUFFIX", true),
    ];
    let mut failed = Vec::new();
    for (name, kept) in cases {
        let mut command = Command::new("git");
        command.env(name, "chosen");
        clear_git_overrides(&mut command);
        let expected = if kept { Some(OsStr::new("chosen")) } else { None };
        if !command.get_envs().any(|entry| entry == (OsStr::new(name), expected)) {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
