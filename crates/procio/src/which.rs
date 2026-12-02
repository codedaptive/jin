//! `which`: where a program would be found on PATH (and PATHEXT on Windows). Looks at files only; runs nothing.
//! It reads this process's PATH and ignores any `Cmd`; for the program a `Cmd` would start (its env and cwd), use
//! `which_for`.
//!
//! No sibling unit tests: it reads this process's PATH and PATHEXT. Its lookup has its own: `which_in` in
//! `which_in_tests.rs` and the candidate names (`path_candidates`) in `path_candidates_tests.rs`. `which` is proved by
//! `which_finds_sh` and `which_misses_an_absent_program` in `tests/run.rs`; on Windows `which_finds_sh` looks up
//! `cmd` and so reaches the PATHEXT branch.

use std::env;
use std::ffi::OsStr;
use std::path::PathBuf;

use crate::which_in::which_in;

/// The executable file `program` names, looked up on this process's PATH; `None` when there is none. On Windows, with a
/// PATHEXT set in this process, its extensions are tried, as cmd.exe does; otherwise the name is tried as given.
pub fn which(program: impl AsRef<OsStr>) -> Option<PathBuf> {
    let pathext = env::var_os("PATHEXT").filter(|_| cfg!(windows));
    which_in(program.as_ref(), env::var_os("PATH").as_deref(), pathext.as_deref())
}
