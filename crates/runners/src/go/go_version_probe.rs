use std::ffi::{OsStr, OsString};
use std::path::Path;

use procio::Cmd;

/// The program and arguments that ask `tool` its version for a run of `base`. For `go`: the program `base` starts
/// when its file name is `go`, else `go`, with the one argument `version`, since go has no `--version` flag
/// (`go --version` exits 2 with `flag provided but not defined: -version`). Any other tool: itself with
/// `--version`. Tensile's own environment is not read. The probe chooses only the program and its arguments: a
/// go.mod `toolchain` line may make `go version` switch toolchains, which the check's env (`GOTOOLCHAIN`) governs.
pub(crate) fn go_version_probe(
    tool: &str,
    base: &Cmd,
    _inherited: &dyn Fn(&str) -> Option<OsString>,
) -> (OsString, Vec<OsString>) {
    if tool != "go" {
        return (tool.into(), vec!["--version".into()]);
    }
    let program = if Path::new(&base.program).file_name() == Some(OsStr::new("go")) {
        base.program.clone()
    } else {
        "go".into()
    };
    (program, vec!["version".into()])
}
