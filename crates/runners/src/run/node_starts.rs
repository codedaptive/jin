//! Where `node` starts a script, read from `node --help` of Node.js v26.12.0 on this machine.
//!
//! "Usage: node [options] [ script.js ] [arguments]" and "node inspect [options] [ script.js | host:port ]
//! [arguments]"; "--  indicate the end of node options"; "-  script read from stdin". An option listed below as
//! valued (the help shows a value: `--require=...`, `-r, --require module`) takes it attached or as the next word
//! (`--require=x` or `-r x`); a listed flag takes none. The script is the first word that is not an option, so
//! `node node_modules/.bin/vitest run` starts the vitest bin.
//!
//! None for the forms that run no script word: `-e, --eval=...`, `-p, --print [...]`, `-` (stdin), `-c, --check`
//! (syntax check only), `-i, --interactive`, `--test` (the test runner), `--run=...` ("Run a script specified in
//! package.json"), `--watch`, `-h`, `-v`, `node inspect`; and for any option not listed below, which may or may not
//! take the next word as its value (an option with an optional value, `--inspect[=[host:]port]`, among them).

use super::option_words::option_words;

const FLAGS: &[&str] = &[
    "--abort-on-uncaught-exception",
    "--cpu-prof",
    "--enable-source-maps",
    "--experimental-strip-types",
    "--experimental-vm-modules",
    "--expose-gc",
    "--frozen-intrinsics",
    "--heap-prof",
    "--no-deprecation",
    "--no-strip-types",
    "--no-warnings",
    "--openssl-legacy-provider",
    "--pending-deprecation",
    "--preserve-symlinks",
    "--preserve-symlinks-main",
    "--throw-deprecation",
    "--trace-deprecation",
    "--trace-exit",
    "--trace-uncaught",
    "--trace-warnings",
    "--use-bundled-ca",
    "--use-openssl-ca",
    "--use-system-ca",
    "--zero-fill-buffers",
];

const VALUED: &[&str] = &[
    "-r",
    "--require",
    "--import",
    "--loader",
    "--experimental-loader",
    "-C",
    "--conditions",
    "--cpu-prof-dir",
    "--diagnostic-dir",
    "--disable-warning",
    "--dns-result-order",
    "--env-file",
    "--env-file-if-exists",
    "--heap-prof-dir",
    "--icu-data-dir",
    "--max-http-header-size",
    "--openssl-config",
    "--redirect-warnings",
    "--title",
    "--unhandled-rejections",
];

/// The index of the script word `node` at `run[at]` starts, or None when the form cannot be read for certain: a
/// string or stdin program, a mode that runs no script, an option the help list above does not hold, or no script.
pub(crate) fn node_starts(run: &[String], at: usize) -> Option<usize> {
    let mut next = at + 1;
    loop {
        let word = run.get(next)?;
        if word == "--" {
            return run.get(next + 1).map(|_| next + 1);
        }
        if word == "inspect" && next == at + 1 {
            return None;
        }
        if !word.starts_with('-') {
            return Some(next);
        }
        next += option_words(word, FLAGS, VALUED)?;
    }
}
