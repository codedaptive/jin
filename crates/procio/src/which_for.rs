//! `which_for`: the program a `Cmd` would start, found the way the run will look for it. Looks at files only; runs
//! nothing.
//!
//! No sibling unit tests: it reads this process's environment and files. Its placement and PATHEXT rules are proved
//! by `find_program_tests.rs`; its PATH precedence (`cmd.env` over `cmd.env_remove` over this process's) by
//! `resolve_program_tests.rs`, which runs the same lookup under Windows' rules; the call itself by
//! `tests/which_for.rs`.

use std::path::PathBuf;

use crate::find_program::find_program;
use crate::is_executable::is_executable;
use crate::Cmd;

/// The executable file the program of `cmd` names, found the way the run will look for it, on every platform;
/// `None` when there is none. With `cmd.cwd` set, a relative PATH entry is looked in under that cwd on unix (where
/// the system searches after changing to it) and against this process's folder on Windows (as the spawn resolves it).
///
/// PATH is the Cmd's own: `cmd.env` over `cmd.env_remove` over this process's, compared ignoring case on Windows. On
/// Windows PATHEXT's extensions are tried (the command's, else this process's, else the default). A program holding
/// a separator, with `cmd.cwd` set, is looked for under that cwd (made absolute when the cwd is relative); a bare
/// name reads the cwd only through a relative PATH entry on unix (above). With no PATH a bare name gives `None`,
/// though the system may still search its own default path when the program starts.
pub fn which_for(cmd: &Cmd) -> Option<PathBuf> {
    find_program(cmd, None, &[], |name| std::env::var_os(name), is_executable, cfg!(windows))
}
