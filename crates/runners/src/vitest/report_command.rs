/// The reporter the runner asks for: it prints one line per test, which `read_tests` reads into one entry each.
const VERBOSE: &str = "--reporter=verbose";

/// Programs that start another program named later in the run: `npx vitest run`, `pnpm exec vitest`,
/// `node node_modules/.bin/vitest run`.
const LAUNCHERS: &[&str] = &["npx", "pnpx", "pnpm", "yarn", "bunx", "bun", "node", "npm", "env"];

/// The check's `run` words with `--reporter=verbose` appended at the end when the run starts vitest, so a check
/// written plainly gives one entry per test. A run starts vitest when its program (the first word) has the base name
/// `vitest` (`vitest run`, `node_modules/.bin/vitest run`), or when the program is a JavaScript launcher (one of
/// `LAUNCHERS`) and a later word has the base name `vitest` (`npx vitest run`, `yarn vitest`). Any other run is left
/// as written: under another program a `vitest` word is not vitest (`make vitest` is a make target, and make would
/// reject the flag), and `npm test` keeps the flag for npm, not the script. The words come back unchanged too when
/// one is `--reporter` or starts with `--reporter=`: the user's own reporter choice stays, and a reporter that names
/// no test, like `dot`, is read as what it prints.
pub(crate) fn report_command(run: &[String]) -> Vec<String> {
    let names_reporter = run.iter().any(|word| word == "--reporter" || word.starts_with("--reporter="));
    let mut words = run.to_vec();
    if starts_vitest(run) && !names_reporter {
        words.push(VERBOSE.to_string());
    }
    words
}

/// Whether the run starts vitest, by the rule `report_command` gives.
fn starts_vitest(run: &[String]) -> bool {
    let Some(program) = run.first().map(|word| base_name(word)) else {
        return false;
    };
    program == "vitest"
        || (LAUNCHERS.contains(&program) && run.iter().skip(1).any(|word| base_name(word) == "vitest"))
}

/// The word after its last `/`.
fn base_name(word: &str) -> &str {
    word.rsplit_once('/').map_or(word, |(_, base)| base)
}
