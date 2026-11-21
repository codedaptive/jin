use std::ffi::OsString;
use std::path::Path;

use procio::Cmd;

/// Variables that would point git at another repository, index or object store, or change how it reads pathspecs.
/// git sets several of them when it runs a hook, so a `tn` started from a hook would inherit them.
const CLEARED: [&str; 12] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_PREFIX",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
    "GIT_COMMON_DIR",
    "GIT_NAMESPACE",
];

/// `LC_ALL=C` keeps git's messages the same in every locale; `GIT_TERMINAL_PROMPT=0` stops git waiting on a
/// credentials prompt; `GIT_OPTIONAL_LOCKS=0` stops read-only commands taking the index lock.
const SET: [(&str, &str); 3] = [("LC_ALL", "C"), ("GIT_TERMINAL_PROMPT", "0"), ("GIT_OPTIONAL_LOCKS", "0")];

/// `git -C <repo> <args>` with the variables above cleared and set. It mirrors procio's own `git_cmd`, which procio
/// keeps crate-private, until procio exports one.
pub(crate) fn git_command(repo: &Path, args: Vec<OsString>) -> Cmd {
    Cmd {
        args: [OsString::from("-C"), repo.as_os_str().to_os_string()].into_iter().chain(args).collect(),
        env: SET.iter().map(|(name, value)| (OsString::from(name), OsString::from(value))).collect(),
        env_remove: CLEARED.iter().map(OsString::from).collect(),
        ..Cmd::new("git")
    }
}
