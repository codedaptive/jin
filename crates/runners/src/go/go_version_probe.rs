use std::ffi::OsString;

use procio::Cmd;

use checks::program_base_name;

/// The program and arguments that ask `tool` its version for a run of `base`. For `go`: the program `base` starts
/// when its base name is `go` (`checks::program_base_name`), else `go`, with the one argument `version`, since go has
/// no `--version` flag (`go --version` exits 2 with `flag provided but not defined: -version`). Any other tool: itself
/// with `--version`. Jin's own environment is not read. The probe chooses only the program and its arguments: a
/// go.mod `toolchain` line may make `go version` switch toolchains, which the check's env (`GOTOOLCHAIN`) governs.
pub(crate) fn go_version_probe(
    tool: &str,
    base: &Cmd,
    _inherited: &dyn Fn(&str) -> Option<OsString>,
) -> Option<(OsString, Vec<OsString>)> {
    if tool != "go" {
        return Some((tool.into(), vec!["--version".into()]));
    }
    let program = if program_base_name(&base.program.to_string_lossy()) == "go" {
        base.program.clone()
    } else {
        "go".into()
    };
    Some((program, vec!["version".into()]))
}
