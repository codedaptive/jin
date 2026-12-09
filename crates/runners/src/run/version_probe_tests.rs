use std::ffi::OsString;
use std::path::Path;

use checks::Kind;

use super::run_command::run_command;
use super::test_check::check;
use super::version_probe::version_probe;

/// One case: the check's words, its `RUSTC` env, the inherited `RUSTC`, and the expected cargo and rustc probes.
struct Row<'a> {
    name: &'a str,
    run: &'a [&'a str],
    check_rustc: Option<&'a str>,
    inherited_rustc: Option<&'a str>,
    cargo: (&'a str, &'a [&'a str]),
    rustc: (&'a str, &'a [&'a str]),
}

#[test]
fn version_probe_selects_the_program_and_toolchain() {
    let rows = [
        Row {
            name: "script check",
            run: &["sh", "check.sh"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("cargo", &["--version"]),
            rustc: ("rustc", &["--version"]),
        },
        Row {
            name: "script argument that looks like a selector is not one",
            run: &["sh", "+nightly"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("cargo", &["--version"]),
            rustc: ("rustc", &["--version"]),
        },
        Row {
            name: "cargo path keeps selector",
            run: &["/usr/bin/cargo", "+nightly", "test"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("/usr/bin/cargo", &["+nightly", "--version"]),
            rustc: ("rustc", &["+nightly", "--version"]),
        },
        Row {
            name: "cargo script is not cargo executable",
            run: &["./cargo.sh", "test"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("cargo", &["--version"]),
            rustc: ("rustc", &["--version"]),
        },
        Row {
            name: "cargo executable extension",
            run: &["cargo.exe", "+nightly", "test"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("cargo.exe", &["+nightly", "--version"]),
            rustc: ("rustc", &["+nightly", "--version"]),
        },
        Row {
            name: "no selector",
            run: &["cargo", "test"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("cargo", &["--version"]),
            rustc: ("rustc", &["--version"]),
        },
        Row {
            name: "+nightly",
            run: &["cargo", "+nightly", "test"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("cargo", &["+nightly", "--version"]),
            rustc: ("rustc", &["+nightly", "--version"]),
        },
        Row {
            name: "+1.80.0",
            run: &["cargo", "+1.80.0", "test"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("cargo", &["+1.80.0", "--version"]),
            rustc: ("rustc", &["+1.80.0", "--version"]),
        },
        Row {
            name: "a later + is not a selector",
            run: &["cargo", "test", "+foo"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("cargo", &["--version"]),
            rustc: ("rustc", &["--version"]),
        },
        Row {
            name: "a bare + is not a selector",
            run: &["cargo", "+", "test"],
            check_rustc: None,
            inherited_rustc: None,
            cargo: ("cargo", &["--version"]),
            rustc: ("rustc", &["--version"]),
        },
        Row {
            name: "check RUSTC path takes no selector",
            run: &["cargo", "+nightly", "test"],
            check_rustc: Some("/opt/rustc"),
            inherited_rustc: None,
            cargo: ("cargo", &["+nightly", "--version"]),
            rustc: ("/opt/rustc", &["--version"]),
        },
        Row {
            name: "check RUSTC bare name keeps the selector",
            run: &["cargo", "+nightly", "test"],
            check_rustc: Some("rustc-custom"),
            inherited_rustc: None,
            cargo: ("cargo", &["+nightly", "--version"]),
            rustc: ("rustc-custom", &["+nightly", "--version"]),
        },
        Row {
            name: "inherited RUSTC path takes no selector",
            run: &["cargo", "+nightly", "test"],
            check_rustc: None,
            inherited_rustc: Some("/usr/local/bin/rustc"),
            cargo: ("cargo", &["+nightly", "--version"]),
            rustc: ("/usr/local/bin/rustc", &["--version"]),
        },
        Row {
            name: "check RUSTC beats inherited",
            run: &["cargo", "+nightly", "test"],
            check_rustc: Some("/opt/rustc"),
            inherited_rustc: Some("/usr/local/bin/rustc"),
            cargo: ("cargo", &["+nightly", "--version"]),
            rustc: ("/opt/rustc", &["--version"]),
        },
        Row {
            name: "check RUSTC relative path is passed as written",
            run: &["cargo", "+nightly", "test"],
            check_rustc: Some("./rustc.sh"),
            inherited_rustc: None,
            cargo: ("cargo", &["+nightly", "--version"]),
            rustc: ("./rustc.sh", &["--version"]),
        },
    ];
    for row in rows {
        let mut check = check(Kind::Test, Some("cargo"), row.run);
        if let Some(path) = row.check_rustc {
            check.env.insert("RUSTC".into(), path.into());
        }
        let base = run_command(&check, Path::new("/repo"), &[]);
        for (tool, (program, args)) in [("cargo", row.cargo), ("rustc", row.rustc)] {
            let expected: (OsString, Vec<OsString>) = (program.into(), args.iter().map(Into::into).collect());
            let probe = version_probe(tool, &base, row.inherited_rustc.map(Into::into));
            assert_eq!(probe, expected, "{}: {tool}", row.name);
        }
    }
}
