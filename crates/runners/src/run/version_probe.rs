//! `version_probe`: the program and arguments that ask a tool its version for a check's run.

use std::ffi::{OsStr, OsString};
use std::path::{is_separator, Path};

use procio::Cmd;

/// The program and arguments that ask `tool` its version for a run of `base`. When `base` starts cargo itself (file
/// stem `cargo`, no extension or `exe`) and its first argument is `+<toolchain>`, that argument is the rustup selector
/// the run uses, so it is kept before `--version`; no later argument is a selector, and when `base` starts anything
/// else (a script, a shell) there is no selector, since its first argument belongs to that program. For `cargo`: when
/// `base` starts cargo itself, that program with the selector; otherwise `cargo --version`. The probe runs with
/// `base`'s `cwd` and env (`probe_cmd`), so a bare name is looked up on the check's PATH in the check's folder. A
/// toolchain a script chooses for itself (`cargo +nightly` inside `check.sh`) is state the check does not declare
/// (spec s8, what a receipt cannot know): declare it where Jin reads it (the selector in `run`, `RUSTUP_TOOLCHAIN` in
/// the check's `env`, or a rust-toolchain file), or set `fresh = true`. For `rustc`: the `RUSTC` set (the last one in
/// `base`'s env, else `inherited_rustc`), else `rustc`; a bare name is looked up on PATH, normally the rustup proxy,
/// so it gets the selector when there is one, while a value holding a path separator is a path, not a rustup proxy,
/// and gets `--version` alone. A relative path is passed as written and procio resolves it under `base`'s folder. Any
/// other tool: itself with `--version`.
pub(crate) fn version_probe(tool: &str, base: &Cmd, inherited_rustc: Option<OsString>) -> (OsString, Vec<OsString>) {
    let starts_cargo = is_cargo(&base.program);
    let selector = base
        .args
        .first()
        .filter(|arg| starts_cargo && arg.len() > 1 && arg.as_encoded_bytes().starts_with(b"+"));
    let with_selector = || selector.into_iter().cloned().chain(["--version".into()]).collect();
    match tool {
        "cargo" if starts_cargo => (base.program.clone(), with_selector()),
        "cargo" => ("cargo".into(), vec!["--version".into()]),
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

/// Whether `program` is cargo itself: file stem `cargo`, with no extension or `exe` (any case).
fn is_cargo(program: &OsStr) -> bool {
    let path = Path::new(program);
    path.file_stem() == Some(OsStr::new("cargo"))
        && path.extension().is_none_or(|ext| ext.eq_ignore_ascii_case("exe"))
}
