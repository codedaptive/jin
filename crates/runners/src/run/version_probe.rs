//! `version_probe`: the program and arguments that ask a tool its version for a check's run.

use std::ffi::OsString;
use std::path::is_separator;

use procio::Cmd;

/// The program and arguments that ask `tool` its version for a run of `base`. `base`'s first argument, when it is
/// `+<toolchain>`, is the rustup selector the run uses, so it is kept before `--version`; no later argument is a
/// selector. For `cargo`: the program `base` starts, with the selector. For `rustc`: the `RUSTC` set (the last one in
/// `base`'s env, else `inherited_rustc`), else `rustc`; a bare name is looked up on PATH, normally the rustup proxy,
/// so it gets the selector, while a value holding a path separator is a path, not a rustup proxy, and gets
/// `--version` alone. A relative path is passed as written and procio resolves it under `base`'s folder, where the
/// probe runs (`probe_cmd` sets `base`'s `cwd`). Any other tool: itself with `--version`.
pub(crate) fn version_probe(tool: &str, base: &Cmd, inherited_rustc: Option<OsString>) -> (OsString, Vec<OsString>) {
    let selector = base
        .args
        .first()
        .filter(|arg| arg.len() > 1 && arg.as_encoded_bytes().starts_with(b"+"));
    let with_selector = || selector.into_iter().cloned().chain(["--version".into()]).collect();
    match tool {
        "cargo" => (base.program.clone(), with_selector()),
        "rustc" => {
            let program = base
                .env
                .iter()
                .rev()
                .find(|(name, _)| name == "RUSTC")
                .map(|(_, value)| value.clone())
                .or(inherited_rustc)
                .unwrap_or_else(|| "rustc".into());
            if program.to_string_lossy().chars().any(is_separator) {
                (program, vec!["--version".into()])
            } else {
                (program, with_selector())
            }
        }
        other => (other.into(), vec!["--version".into()]),
    }
}
