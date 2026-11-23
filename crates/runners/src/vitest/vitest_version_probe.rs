use std::ffi::OsString;
use std::path::Path;

use procio::Cmd;

/// The program and arguments that ask `tool` its version for a run of `base`. vitest is asked through the program
/// the run starts, by its base name: `vitest` itself, `npx --no-install vitest`, `pnpm exec vitest`,
/// `yarn --silent exec -- vitest`, `bunx --no-install vitest` or `bun x --no-install vitest`, each with `--version`;
/// any other program, `vitest --version` from PATH. A probe never downloads: `--no-install` holds npx, bunx and
/// `bun x` to what is installed, and pnpm exec and yarn exec run only installed binaries. It never runs a package
/// script: each form starts the program alone, where `yarn vitest` would run a script named vitest first; `--silent`
/// keeps yarn's own lines out, so vitest's line comes first. Any other tool is asked `<tool> --version`. Tensile's
/// own environment (`_inherited`) is not needed.
pub(crate) fn vitest_version_probe(
    tool: &str,
    base: &Cmd,
    _inherited: &dyn Fn(&str) -> Option<OsString>,
) -> (OsString, Vec<OsString>) {
    let args = |words: &[&str]| words.iter().map(OsString::from).collect();
    if tool != "vitest" {
        return (tool.into(), args(&["--version"]));
    }
    let program = base.program.clone();
    match Path::new(&base.program).file_name().and_then(|name| name.to_str()) {
        Some("vitest") => (program, args(&["--version"])),
        Some("npx") => (program, args(&["--no-install", "vitest", "--version"])),
        Some("pnpm") => (program, args(&["exec", "vitest", "--version"])),
        Some("yarn") => (program, args(&["--silent", "exec", "--", "vitest", "--version"])),
        Some("bunx") => (program, args(&["--no-install", "vitest", "--version"])),
        Some("bun") => (program, args(&["x", "--no-install", "vitest", "--version"])),
        _ => ("vitest".into(), args(&["--version"])),
    }
}
