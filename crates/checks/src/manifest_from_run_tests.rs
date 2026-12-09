use crate::manifest_from_run::manifest_from_run;
use crate::{Check, Cover, Kind};

/// A case's name, the check file, the run's words, and the manifest (`None` for none) or the error.
type Row = (&'static str, &'static str, &'static [&'static str], Result<Option<&'static str>, &'static str>);

#[test]
fn manifest_from_run_resolves_the_manifest_or_says_what_is_wrong() {
    let app = "crates/app/jin.toml";
    let rows: [Row; 9] = [
        ("none, -p and --exclude not read", "jin.toml", &["cargo", "test", "-p", "a", "--workspace", "--exclude", "b"], Ok(None)),
        ("from the top", "jin.toml", &["cargo", "test", "--manifest-path", "crates/core/Cargo.toml"], Ok(Some("crates/core/Cargo.toml"))),
        ("up a folder, by =", app, &["cargo", "test", "--manifest-path=../core/Cargo.toml"], Ok(Some("crates/core/Cargo.toml"))),
        ("the same one twice", app, &["cargo", "test", "--manifest-path", "Cargo.toml", "--manifest-path=./Cargo.toml"], Ok(Some("crates/app/Cargo.toml"))),
        (
            "two manifests",
            "jin.toml",
            &["cargo", "test", "--manifest-path", "a/Cargo.toml", "--manifest-path", "b/Cargo.toml"],
            Err("the command names two manifests, `a/Cargo.toml` and `b/Cargo.toml`"),
        ),
        ("outside the repository", "jin.toml", &["cargo", "test", "--manifest-path", "../x/Cargo.toml"], Err("--manifest-path ../x/Cargo.toml: the path leaves the repository")),
        ("absolute", "jin.toml", &["cargo", "test", "--manifest-path", "/x/Cargo.toml"], Err("--manifest-path /x/Cargo.toml: the path is absolute")),
        ("not a Cargo.toml", app, &["cargo", "test", "--manifest-path", "../core"], Err("--manifest-path ../core names crates/core, which is not a Cargo.toml")),
        ("no value", "jin.toml", &["cargo", "test", "--manifest-path"], Err("--manifest-path has no value")),
    ];
    let mut failures = Vec::new();
    for (name, file, run, expected) in rows {
        let run = run.iter().map(|word| (*word).to_owned()).collect();
        let check = Check::new("example".into(), file.into(), run, Kind::Test, Cover::Package(None));
        let got = manifest_from_run(&check);
        if got != expected.map(|found| found.map(str::to_owned)).map_err(str::to_owned) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
