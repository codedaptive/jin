use std::ffi::OsString;
use std::process::Command;

pub fn clear_git_overrides(command: &mut Command) {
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
        "GIT_PREFIX",
        "GIT_LITERAL_PATHSPECS",
        "GIT_GLOB_PATHSPECS",
        "GIT_NOGLOB_PATHSPECS",
        "GIT_ICASE_PATHSPECS",
        "GIT_CONFIG",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CONFIG_COUNT",
    ] {
        command.env_remove(name);
    }
    let explicit: Vec<OsString> = command.get_envs().map(|(name, _)| name.to_owned()).collect();
    for name in std::env::vars_os().map(|(name, _)| name).chain(explicit) {
        #[cfg(windows)]
        let name = name.to_ascii_uppercase();
        let bytes = name.as_encoded_bytes();
        let numbered = [b"GIT_CONFIG_KEY_".as_slice(), b"GIT_CONFIG_VALUE_"]
            .iter()
            .filter_map(|prefix| bytes.strip_prefix(*prefix))
            .any(|number| !number.is_empty() && number.iter().all(u8::is_ascii_digit));
        if numbered {
            command.env_remove(&name);
        }
    }
}
