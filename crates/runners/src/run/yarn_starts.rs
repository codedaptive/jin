//! Where `yarn` starts a program, read from yarn 1.22.22 on this machine.
//!
//! `yarn --help`: "Usage: yarn [command] [flags]", with the commands `exec`, `node` and `run` ("Runs a defined
//! package script", `yarn help run`) and the options read here: the flags listed in `FLAGS`, and `--cwd <cwd>`,
//! `--cache-folder <path>`, `--mutex <type>[:specifier]`, `--registry <url>`, `--otp <otpcode>` and the rest of
//! `VALUED`. `--emoji [bool]`, `--prod, --production [prod]` and `--scripts-prepend-node-path [bool]` take their value
//! only sometimes, so they give None, as do `-v` and `-h`.
//!
//! yarn's `lib/cli.js`: the caller splits argv at the first `--` and passes the words after it as `endArgs` (lines
//! 89283-89288). `main()` (line 88703) takes the first word that is neither an option nor an option's value as the
//! command (88774-88787) and runs a word that is no yarn command as `run` (88824-88828). For the `PROXY_COMMANDS`
//! `run` and `node` (88836-88853) the words after the script name (after `node` itself for `node`) are passed on
//! verbatim (live: `yarn run vitest a.test.ts -t P --reporter=verbose` passed every word on), but only while `endArgs`
//! is empty, and a `--into <dir>` directly after the name is yarn's own (it changes the folder, not what starts); with
//! a `--` anywhere, yarn's own option parser reads the words before it, so that form gives None. `exec`
//! (84251-84262) is no proxy command: `yarn exec vitest run a.test.ts -t P --reporter=verbose` started vitest with
//! only `[run] [a.test.ts]` (live), so `exec` gives None.
//!
//! Script rule: yarn 1 has no form that starts only a program and passes the words through, so `yarn <name>` and
//! `yarn run <name>` are read as starting the named word. `run` (62066-62091) looks up the project's package.json
//! scripts first: where the project has a script of exactly that name, that script runs instead and is given the
//! added words (live: a script named vitest ran with `run -t pat` appended). `yarn node <file>` gives the index of
//! `node`, which `tool_at` follows through node's reader; a yarn command such as `install` gives its own index, which
//! `tool_at` rejects as not the tool.

use super::option_words::option_words;

const FLAGS: &[&str] = &[
    "--no-default-rc",
    "--verbose",
    "--offline",
    "--prefer-offline",
    "--enable-pnp",
    "--pnp",
    "--disable-pnp",
    "--strict-semver",
    "--json",
    "--ignore-scripts",
    "--har",
    "--ignore-platform",
    "--ignore-engines",
    "--ignore-optional",
    "--force",
    "--skip-integrity-check",
    "--check-files",
    "--no-bin-links",
    "--flat",
    "--no-lockfile",
    "--pure-lockfile",
    "--frozen-lockfile",
    "--update-checksums",
    "--link-duplicates",
    "-s",
    "--silent",
    "--no-progress",
    "--non-interactive",
    "--no-node-version-check",
    "--focus",
];

const VALUED: &[&str] = &[
    "--use-yarnrc",
    "--link-folder",
    "--global-folder",
    "--modules-folder",
    "--preferred-cache-folder",
    "--cache-folder",
    "--mutex",
    "--cwd",
    "--proxy",
    "--https-proxy",
    "--registry",
    "--network-concurrency",
    "--network-timeout",
    "--otp",
];

/// The index of the word `yarn` at `run[at]` starts: the command word, or the word after `run`; None when the form
/// cannot be read for certain: `exec`, an option the help does not list or whose value is optional, no command word,
/// `run` followed by an option or nothing, or a `--` anywhere after the started word.
pub(crate) fn yarn_starts(run: &[String], at: usize) -> Option<usize> {
    let mut next = at + 1;
    let started = loop {
        let word = run.get(next)?;
        match word.as_str() {
            "exec" => return None,
            "run" => break run.get(next + 1).filter(|name| !name.starts_with('-')).map(|_| next + 1)?,
            _ if word.starts_with('-') => next += option_words(word, FLAGS, VALUED)?,
            _ => break next,
        }
    };
    (!run[started + 1..].iter().any(|word| word == "--")).then_some(started)
}
