//! The launchers of spec s10, one row each, with the option lists their readers in the runners lane take from each
//! launcher's help and source.

use crate::Launcher;

/// The seven launchers in spec s10's order: yarn, bun, poetry, pipenv, pdm, hatch and rye. Each row's lists are
/// copied word for word, in the same order, from the runners reader its comment names, read from the tool version
/// that reader's header names.
// Skipped by rustfmt: written one word per line, the lists would take the file past 150 lines.
#[rustfmt::skip]
pub const LAUNCHERS: &[Launcher] = &[
    // yarn 1.22.22: crates/runners/src/run/yarn_starts.rs, FLAGS and VALUED.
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
    // bun 1.4.5: crates/runners/src/run/bun_starts.rs, FLAGS and VALUED, read after `x`; an option before `x` is
    // not read there.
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
    // poetry 2.5.1: crates/runners/src/run/poetry_starts.rs, FLAGS and VALUED on both sides of `run`, since poetry
    // moves the options written after `run` to before it.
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
    // pipenv 2026.11.0: crates/runners/src/run/pipenv_starts.rs, FLAGS and VALUED before `run`, `--system` after it.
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
    // pdm 2.29.7: crates/runners/src/run/pdm_starts.rs, GLOBAL_FLAGS and GLOBAL_VALUED before `run`, RUN_FLAGS and
    // RUN_VALUED after it.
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
    // hatch 1.18.2: crates/runners/src/run/hatch_starts.rs, GLOBAL_FLAGS and GLOBAL_VALUED before `run`; after it,
    // the `+` and `-` selections.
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
    // rye 0.44.0: crates/runners/src/run/rye_starts.rs, `--env-file` before `run` and `--pyproject` after it.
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
