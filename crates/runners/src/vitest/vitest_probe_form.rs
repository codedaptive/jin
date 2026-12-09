//! `vitest_probe_form`: the one place the program and arguments that ask a run's vitest its version are decided.
//!
//! No sibling unit tests: `vitest_version_probe_tests` proves each form it gives, and `vitest_probe_plan_tests` the
//! runs it gives none for.

use std::ffi::OsString;

use procio::Cmd;

use crate::run::tool_at;
use checks::program_base_name;

/// The program and arguments that ask the vitest a run of `base` starts its version, chosen by the run's program's
/// base name: `vitest` itself, `npx --no-install vitest`, `pnpm exec vitest`, `yarn --silent exec -- vitest`,
/// `bunx --no-install vitest` or `bun x --no-install vitest`, each with `--version`; for `node`, node with the script
/// word it starts when that word is vitest by its base name (`node node_modules/.bin/vitest run` gives
/// `node node_modules/.bin/vitest --version`), found by the reader's own rule (`tool_at`, with node the one launcher
/// followed, so the script is the word node itself starts). None for any other form: Jin cannot tell which vitest
/// runs. A probe never downloads: `--no-install` holds npx, bunx and `bun x` to what is installed, and pnpm exec and
/// yarn exec run only installed binaries. It never runs a package script: each form starts the program alone, where
/// `yarn vitest` would run a script named vitest first; `--silent` keeps yarn's own lines out, so vitest's line comes
/// first.
pub(super) fn vitest_probe_form(base: &Cmd) -> Option<(OsString, Vec<OsString>)> {
    let args = |words: &[&str]| words.iter().map(OsString::from).collect();
    let program = base.program.clone();
    match program_base_name(&base.program.to_string_lossy()) {
        "vitest" => Some((program, args(&["--version"]))),
        "npx" => Some((program, args(&["--no-install", "vitest", "--version"]))),
        "pnpm" => Some((program, args(&["exec", "vitest", "--version"]))),
        "yarn" => Some((program, args(&["--silent", "exec", "--", "vitest", "--version"]))),
        "bunx" => Some((program, args(&["--no-install", "vitest", "--version"]))),
        "bun" => Some((program, args(&["x", "--no-install", "vitest", "--version"]))),
        "node" => {
            let run: Vec<String> =
                std::iter::once(&base.program).chain(&base.args).map(|w| w.to_string_lossy().into_owned()).collect();
            let script = base.args.get(tool_at(&run, "vitest", |name| name == "node")?.checked_sub(1)?)?;
            Some((program, vec![script.clone(), "--version".into()]))
        }
        _ => None,
    }
}
