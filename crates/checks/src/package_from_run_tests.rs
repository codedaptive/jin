use std::collections::BTreeMap;

use crate::package_from_run::package_from_run;
use crate::package_in_run::PackageInRun;
use crate::{Check, Cover, Kind};

/// A cargo check declared in `file` with no `package`, running `run`.
fn run_check(file: &str, run: &[&str]) -> Check {
    Check {
        id: "example".into(),
        file: file.into(),
        line: 1,
        col: 1,
        run: run.iter().map(|word| (*word).to_owned()).collect(),
        kind: Kind::Test,
        runner: Some("cargo".into()),
        cover: Cover::Package(None),
        starts: None,
        also: vec![],
        outside: vec![],
        ignore: vec![],
        env: BTreeMap::new(),
        tools: vec![],
        level: None,
        limit_secs: None,
        results: None,
        broken_when: vec![],
        platforms: vec![],
        fresh: None,
        parallel: false,
        signed: false,
    }
}

/// A case's name, the check file, the run's words, and the expected name and manifest (`None` for no package in the
/// run) or the error's text before the fix.
type Row = (&'static str, &'static str, &'static [&'static str], Result<Option<(Option<&'static str>, Option<&'static str>)>, &'static str>);

#[test]
fn package_from_run_reads_the_name_and_manifest_or_names_the_fix() {
    let top = "tensile.toml";
    let app = "crates/app/tensile.toml";
    let rows: [Row; 19] = [
        ("none", top, &["cargo", "test", "--lib"], Ok(None)),
        ("-p", top, &["cargo", "test", "-p", "app"], Ok(Some((Some("app"), None)))),
        ("--package", top, &["cargo", "test", "--package", "app", "--lib"], Ok(Some((Some("app"), None)))),
        ("--package=", top, &["cargo", "test", "--package=app"], Ok(Some((Some("app"), None)))),
        ("--manifest-path from the top", top, &["cargo", "test", "--manifest-path", "crates/core/Cargo.toml"], Ok(Some((None, Some("crates/core/Cargo.toml"))))),
        ("--manifest-path from a subfolder", app, &["cargo", "test", "--manifest-path", "Cargo.toml"], Ok(Some((None, Some("crates/app/Cargo.toml"))))),
        ("--manifest-path up a folder", app, &["cargo", "test", "--manifest-path", "../core/Cargo.toml"], Ok(Some((None, Some("crates/core/Cargo.toml"))))),
        ("--manifest-path=", app, &["cargo", "test", "--manifest-path=../core/Cargo.toml"], Ok(Some((None, Some("crates/core/Cargo.toml"))))),
        ("both", top, &["cargo", "test", "-p", "app", "--manifest-path", "crates/app/Cargo.toml"], Ok(Some((Some("app"), Some("crates/app/Cargo.toml"))))),
        ("the same manifest twice", app, &["cargo", "test", "--manifest-path", "Cargo.toml", "--manifest-path=./Cargo.toml"], Ok(Some((None, Some("crates/app/Cargo.toml"))))),
        ("words after -- ignored", top, &["cargo", "test", "--", "-p", "x"], Ok(None)),
        ("-p as the last word", top, &["cargo", "test", "-p"], Err("-p has no value")),
        ("--package before --", top, &["cargo", "test", "--package", "--", "app"], Err("--package has no value")),
        ("--manifest-path= empty", top, &["cargo", "test", "--manifest-path="], Err("--manifest-path has no value")),
        ("two names", top, &["cargo", "test", "-p", "app", "--package", "core"], Err("the command names two packages, `app` and `core`")),
        ("two manifests", top, &["cargo", "test", "--manifest-path", "crates/app/Cargo.toml", "--manifest-path", "crates/core/Cargo.toml"], Err("the command names two manifests, `crates/app/Cargo.toml` and `crates/core/Cargo.toml`")),
        ("outside the repository", top, &["cargo", "test", "--manifest-path", "../../x/Cargo.toml"], Err("--manifest-path ../../x/Cargo.toml: the path leaves the repository")),
        ("absolute", top, &["cargo", "test", "--manifest-path", "/x/Cargo.toml"], Err("--manifest-path /x/Cargo.toml: the path is absolute")),
        ("not a Cargo.toml", app, &["cargo", "test", "--manifest-path", "../core"], Err("--manifest-path ../core names crates/core, which is not a Cargo.toml")),
    ];
    let mut failures = Vec::new();
    for (name, file, run, expected) in rows {
        let got = package_from_run(&run_check(file, run)).map_err(|e| (e.to_string(), e.is_read_failure()));
        let expected = expected
            .map(|found| {
                found.map(|(name, manifest)| PackageInRun { name: name.map(str::to_owned), manifest: manifest.map(str::to_owned) })
            })
            .map_err(|what| {
                (format!("check `example`: {what}: name the package with `package`, or fix the command"), false)
            });
        if got != expected {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
