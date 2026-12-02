//! The option lists are copied from uv's own help on this machine (`uv --help`, `uv run --help`, `uvx --help`, which
//! `uv tool run --help` matches); a list per section keeps them checkable against it.

use super::option_words::option_words;
use super::program_base_name::program_base_name;

/// `uv [OPTIONS] <COMMAND>`: the options `uv --help` lists, which every subcommand also takes.
const GLOBAL_VALUED: &[&str] =
    &["--cache-dir", "--color", "--allow-insecure-host", "--directory", "--project", "--config-file"];
const GLOBAL_FLAGS: &[&str] = &[
    "-n", "--no-cache", "--managed-python", "--no-managed-python", "--no-python-downloads", "-q", "--quiet", "-v",
    "--verbose", "--system-certs", "--offline", "--no-progress", "--no-config",
];
/// Options both `uv run` and `uvx` list beyond the global ones.
const SHARED_VALUED: &[&str] = &[
    "-w", "--with", "--with-editable", "--with-requirements", "--env-file", "--python-platform", "--index",
    "--default-index", "-i", "--index-url", "--extra-index-url", "-f", "--find-links", "--index-strategy",
    "--keyring-provider", "-P", "--upgrade-package", "--upgrade-group", "--resolution", "--prerelease",
    "--fork-strategy", "--exclude-newer", "--exclude-newer-package", "--no-sources-package", "--reinstall-package",
    "--link-mode", "-C", "--config-setting", "--config-settings-package", "--no-build-isolation-package",
    "--no-build-package", "--no-binary-package", "--refresh-package", "-p", "--python",
];
const SHARED_FLAGS: &[&str] = &[
    "--isolated", "--no-env-file", "--no-index", "-U", "--upgrade", "--no-sources", "--reinstall",
    "--compile-bytecode", "--no-build-isolation", "--no-build", "--no-binary", "--refresh",
];
/// Options only `uv run` lists. `-m`/`--module` and `-s`/`--script` take no value: they say how the command word
/// is read (a module, a script path), and that word is still what runs.
const RUN_VALUED: &[&str] = &["--extra", "--no-extra", "--group", "--no-group", "--only-group", "--package"];
const RUN_FLAGS: &[&str] = &[
    "--all-extras", "--no-dev", "--no-default-groups", "--all-groups", "-m", "--module", "--only-dev",
    "--no-editable", "--exact", "--active", "--no-sync", "--locked", "--frozen", "-s", "--script", "--gui-script",
    "--all-packages", "--no-project",
];
/// Options only `uvx` (`uv tool run`) lists.
const TOOL_VALUED: &[&str] =
    &["--from", "-c", "--constraints", "-b", "--build-constraints", "--overrides", "--torch-backend"];
const TOOL_FLAGS: &[&str] = &["--lfs"];

/// What a `uv` or `uvx` at `run[at]` starts: the index of the command word in `uv run [OPTIONS] [COMMAND]`,
/// `uv tool run [OPTIONS] [COMMAND]` or `uvx [OPTIONS] [COMMAND]`, with uv's global options allowed before `run` or
/// `tool run`. A listed option is skipped with its value (`option_words`: the next word, or attached after `=`), and
/// `--` ends the options. With `-m` the command word is a module (`uv run -m pytest`), with `-s` a script path. None
/// for any other subcommand, an option the help does not list (`-h`, `-V`, short options grouped or with a value
/// attached without `=`), or a run that names no command.
pub(crate) fn uv_starts(run: &[String], at: usize) -> Option<usize> {
    let tool_run = |from| command_at(run, from, &[GLOBAL, SHARED, (TOOL_FLAGS, TOOL_VALUED)]);
    if program_base_name(run.get(at)?) == "uvx" {
        return tool_run(at + 1);
    }
    let subcommand = command_at(run, at + 1, &[GLOBAL])?;
    match (run[subcommand].as_str(), run.get(subcommand + 1).map(String::as_str)) {
        ("run", _) => command_at(run, subcommand + 1, &[GLOBAL, SHARED, (RUN_FLAGS, RUN_VALUED)]),
        ("tool", Some("run")) => tool_run(subcommand + 2),
        _ => None,
    }
}

/// One help section's flags and valued options.
type Section = (&'static [&'static str], &'static [&'static str]);
const GLOBAL: Section = (GLOBAL_FLAGS, GLOBAL_VALUED);
const SHARED: Section = (SHARED_FLAGS, SHARED_VALUED);

/// The index of the first word from `from` that is not an option of `sections` or its value; after `--`, the word
/// that follows it. None at an unlisted option or the run's end.
fn command_at(run: &[String], from: usize, sections: &[Section]) -> Option<usize> {
    let mut next = from;
    loop {
        let word = run.get(next)?;
        if word == "--" {
            return run.get(next + 1).map(|_| next + 1);
        }
        if !word.starts_with('-') {
            return Some(next);
        }
        next += sections.iter().find_map(|(flags, valued)| option_words(word, flags, valued))?;
    }
}
