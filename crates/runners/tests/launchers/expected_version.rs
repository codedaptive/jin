use super::support::TempDir;
use checks::Check;
use std::process::Command;

/// The version `tool --version` prints, asked of the file `procio::which` finds on this process's PATH: on Windows that
/// reads PATHEXT, so `vitest` is `vitest.cmd`, which a bare `Command::new("vitest")` does not find. The run's own lookup
/// (`which_for` on its command) finds the same file while the check's env sets no PATH or PATHEXT, as `fixture`'s does
/// not; on Windows a yarn run's probe finds the fixture's `node_modules/.bin/vitest.cmd`, which wraps that same vitest,
/// so the version printed is the same.
pub fn expected_version(dir: &TempDir, check: &Check, tool: &str) -> String {
    let program = procio::which(tool).unwrap_or_else(|| panic!("{tool} is not on PATH"));
    let output = Command::new(program).arg("--version").current_dir(dir.path(""))
        .envs(&check.env).output().unwrap();
    assert!(output.status.success(), "{tool} --version: {}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    let prefix = if tool == "vitest" { "vitest/" } else { "pytest " };
    let line = text.lines().next().unwrap();
    line.strip_prefix(prefix).unwrap_or_else(|| panic!("unexpected {tool} version: {text}"))
        .split_whitespace().next().unwrap().to_owned()
}
