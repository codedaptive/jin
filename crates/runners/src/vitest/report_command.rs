use super::is_js_launcher::is_js_launcher;
use crate::run::tool_at;

/// The reporter the runner asks for: it prints one line per test, which `read_tests` reads into one entry each.
const VERBOSE: &str = "--reporter=verbose";

/// The check's `run` words with `--reporter=verbose` appended at the end when the run starts vitest, so a check
/// written plainly gives one entry per test. A run starts vitest when its program (the first word) has the base name
/// `vitest` (`vitest run`, `node_modules/.bin/vitest run`), or when the program is a JavaScript launcher
/// (`is_js_launcher`) and the word the launcher starts has the base name `vitest` (`npx vitest run`,
/// `pnpm exec vitest`); the rule is `tool_at`'s. Any other run is left as written: under another program a `vitest`
/// word is not vitest (`make vitest` is a make target, and make would reject the flag), `npm test` keeps the flag for
/// npm, not the script, and `pnpm vitest` runs a package script named `vitest` when there is one. The
/// words come back unchanged too when one is `--reporter` or starts with `--reporter=`: the user's own reporter
/// choice stays, and a reporter that names no test, like `dot`, is read as what it prints.
pub(crate) fn report_command(run: &[String]) -> Vec<String> {
    let names_reporter = run.iter().any(|word| word == "--reporter" || word.starts_with("--reporter="));
    let mut words = run.to_vec();
    if tool_at(run, "vitest", is_js_launcher).is_some() && !names_reporter {
        words.push(VERBOSE.to_string());
    }
    words
}
