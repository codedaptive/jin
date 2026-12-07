//! The launchers of spec s10, one row each, with option lists read as each row's comment says.

use crate::Launcher;

/// The seven launchers in spec s10's order: yarn, bun, poetry, pipenv, pdm, hatch and rye. The table is where these
/// lists are kept: each row's comment names the tool version and, where it was checked, the help or source its lists
/// were read from.
// Skipped by rustfmt, which would put each list word on a line of its own and take the file past 150 lines; written
// by hand, the lists pack several words to a line.
#[rustfmt::skip]
pub const LAUNCHERS: &[Launcher] = &[
    // yarn 1.22.22: `yarn --help`, the flags and the options that take a value, before `run` or a bare name; the
    // name follows `run` directly (lib/cli.js), so none are listed after it.
    Launcher {
        program: "yarn",
        subcommand: "run",
        bare_name: true,
        flags_before: &[
            "--no-default-rc", "--verbose", "--offline", "--prefer-offline", "--enable-pnp", "--pnp", "--disable-pnp",
            "--strict-semver", "--json", "--ignore-scripts", "--har", "--ignore-platform", "--ignore-engines",
            "--ignore-optional", "--force", "--skip-integrity-check", "--check-files", "--no-bin-links", "--flat",
            "--no-lockfile", "--pure-lockfile", "--frozen-lockfile", "--update-checksums", "--link-duplicates", "-s",
            "--silent", "--no-progress", "--non-interactive", "--no-node-version-check", "--focus",
        ],
        valued_before: &[
            "--use-yarnrc", "--link-folder", "--global-folder", "--modules-folder", "--preferred-cache-folder",
            "--cache-folder", "--mutex", "--cwd", "--proxy", "--https-proxy", "--registry", "--network-concurrency",
            "--network-timeout", "--otp",
        ],
        flags_after: &[],
        valued_after: &[],
        dash_dash: false,
        selections: false,
    },
    // bun 1.4.5: the flags and the options that take a value, after `x`; none are listed before `x`. These lists
    // have not been checked against bun's help in this tree.
    Launcher {
        program: "bun",
        subcommand: "x",
        bare_name: false,
        flags_before: &[],
        valued_before: &[],
        flags_after: &["--bun", "--no-install", "--trust", "--ignore-scripts", "--verbose", "--silent"],
        valued_after: &[
            "-p", "--package", "--cwd", "--env-file", "--minimum-release-age", "--registry", "--ca", "--cafile",
        ],
        dash_dash: false,
        selections: false,
    },
    // poetry 2.5.1: `poetry help run`, the options every poetry command takes, on both sides of `run`, since
    // `Application._configure_run_command` (console/application.py) moves the options written after `run` before it.
    Launcher {
        program: "poetry",
        subcommand: "run",
        bare_name: false,
        flags_before: &[
            "-q", "--quiet", "--ansi", "--no-ansi", "-n", "--no-interaction", "--no-plugins", "--no-cache", "-v", "-vv",
            "-vvv", "--verbose",
        ],
        valued_before: &["-P", "--project", "-C", "--directory"],
        flags_after: &[
            "-q", "--quiet", "--ansi", "--no-ansi", "-n", "--no-interaction", "--no-plugins", "--no-cache", "-v", "-vv",
            "-vvv", "--verbose",
        ],
        valued_after: &["-P", "--project", "-C", "--directory"],
        dash_dash: true,
        selections: false,
    },
    // pipenv 2026.11.0: `pipenv --help` before `run`; `pipenv run --help` and its parser (cli/options.py) give
    // `--system` after it.
    Launcher {
        program: "pipenv",
        subcommand: "run",
        bare_name: false,
        flags_before: &["--verbose", "-v", "--quiet", "-q", "--clear", "--site-packages", "--no-site-packages"],
        valued_before: &["--pypi-mirror", "--python"],
        flags_after: &["--system"],
        valued_after: &[],
        dash_dash: false,
        selections: false,
    },
    // pdm 2.29.7: `pdm --help` before `run`; `pdm run --help` and its parser (cli/commands/run.py) after it.
    Launcher {
        program: "pdm",
        subcommand: "run",
        bare_name: false,
        flags_before: &[
            "-v", "--verbose", "-q", "--quiet", "--no-cache", "-I", "--ignore-python", "-n", "--non-interactive",
        ],
        valued_before: &["-c", "--config"],
        flags_after: &["-v", "--verbose", "-q", "--quiet", "-g", "--global", "-s", "--site-packages", "--recreate"],
        valued_after: &["-p", "--project", "-k", "--skip", "--env", "--env-file", "--working-dir"],
        dash_dash: false,
        selections: false,
    },
    // hatch 1.18.2: `hatch --help` before `run`; after it, the `+` and `-` selections of `hatch run --help`, which
    // cli/run/__init__.py takes as arguments, one word each.
    Launcher {
        program: "hatch",
        subcommand: "run",
        bare_name: false,
        flags_before: &[
            "-v", "--verbose", "-q", "--quiet", "--color", "--no-color", "--interactive", "--no-interactive",
        ],
        valued_before: &["-e", "--env", "-p", "--project", "--data-dir", "--cache-dir", "--config"],
        flags_after: &[],
        valued_after: &[],
        dash_dash: false,
        selections: true,
    },
    // rye 0.44.0: `rye --help` gives `--env-file` before `run`, `rye run --help` gives `--pyproject` after it.
    Launcher {
        program: "rye",
        subcommand: "run",
        bare_name: false,
        flags_before: &[],
        valued_before: &["--env-file"],
        flags_after: &[],
        valued_after: &["--pyproject"],
        dash_dash: false,
        selections: false,
    },
];

#[cfg(test)]
#[path = "launchers_tests.rs"]
mod launchers_tests;
