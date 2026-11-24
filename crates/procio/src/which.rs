//! `which`: where a program would be found on PATH. Looks at files only; runs nothing.
//!
//! No sibling unit tests: it reads this process's PATH. Its lookup (`which_in`) has its own, in
//! `which_in_tests.rs`; `which` itself is proved by `which_finds_sh` and `which_misses_an_absent_program` in
//! `tests/run.rs`.

use std::env;
use std::ffi::OsStr;
use std::path::PathBuf;

use crate::which_in::which_in;

/// The executable file `program` names, looked up on this process's PATH; `None` when there is none.
pub fn which(program: impl AsRef<OsStr>) -> Option<PathBuf> {
    which_in(program.as_ref(), env::var_os("PATH").as_deref())
}
