use crate::{Launcher, LAUNCHERS};

// The expected rows: a second copy of the table, typed out, so a changed word, list or row in LAUNCHERS shows up
// here. Where the lists come from is said in launchers.rs.
#[rustfmt::skip]
const EXPECTED: [Launcher; 7] = [
    Launcher {
        program: "yarn", subcommand: "run", bare_name: true,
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
        flags_after: &[], valued_after: &[], dash_dash: false, selections: false,
    },
    Launcher {
        program: "bun", subcommand: "x", bare_name: false, flags_before: &[], valued_before: &[],
        flags_after: &["--bun", "--no-install", "--trust", "--ignore-scripts", "--verbose", "--silent"],
        valued_after: &[
            "-p", "--package", "--cwd", "--env-file", "--minimum-release-age", "--registry", "--ca", "--cafile",
        ],
        dash_dash: false, selections: false,
    },
    Launcher {
        program: "poetry", subcommand: "run", bare_name: false,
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
        dash_dash: true, selections: false,
    },
    Launcher {
        program: "pipenv", subcommand: "run", bare_name: false,
        flags_before: &["--verbose", "-v", "--quiet", "-q", "--clear", "--site-packages", "--no-site-packages"],
        valued_before: &["--pypi-mirror", "--python"],
        flags_after: &["--system"], valued_after: &[], dash_dash: false, selections: false,
    },
    Launcher {
        program: "pdm", subcommand: "run", bare_name: false,
        flags_before: &[
            "-v", "--verbose", "-q", "--quiet", "--no-cache", "-I", "--ignore-python", "-n", "--non-interactive",
        ],
        valued_before: &["-c", "--config"],
        flags_after: &["-v", "--verbose", "-q", "--quiet", "-g", "--global", "-s", "--site-packages", "--recreate"],
        valued_after: &["-p", "--project", "-k", "--skip", "--env", "--env-file", "--working-dir"],
        dash_dash: false, selections: false,
    },
    Launcher {
        program: "hatch", subcommand: "run", bare_name: false,
        flags_before: &[
            "-v", "--verbose", "-q", "--quiet", "--color", "--no-color", "--interactive", "--no-interactive",
        ],
        valued_before: &["-e", "--env", "-p", "--project", "--data-dir", "--cache-dir", "--config"],
        flags_after: &[], valued_after: &[], dash_dash: false, selections: true,
    },
    Launcher {
        program: "rye", subcommand: "run", bare_name: false, flags_before: &[], valued_before: &["--env-file"],
        flags_after: &[], valued_after: &["--pyproject"], dash_dash: false, selections: false,
    },
];

#[test]
fn the_table_holds_the_seven_launchers_of_spec_s10_in_order() {
    assert_eq!(LAUNCHERS.len(), 7);
    for name in ["yarn", "bun", "poetry", "pipenv", "pdm", "hatch", "rye"] {
        let count = LAUNCHERS.iter().filter(|row| row.program == name).count();
        assert_eq!(count, 1, "{name} rows");
    }
    for (i, expected) in EXPECTED.iter().enumerate() {
        assert_eq!(LAUNCHERS.get(i), Some(expected), "row {i}, {}", expected.program);
    }
}
