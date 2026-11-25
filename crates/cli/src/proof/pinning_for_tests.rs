use checks::{Check, Cover, Kind};

use super::pinning_for;

fn check(runner: Option<&str>) -> Check {
    let mut c = Check::new("unit".into(), "tensile.toml".into(), vec!["make".into(), "test".into()], Kind::Test, Cover::Repository);
    c.runner = runner.map(str::to_string);
    c
}

#[test]
fn pinning_for_names_each_runners_files() {
    let rows: [(Option<&str>, &[&str]); 5] = [
        (Some("cargo"), &["Cargo.lock", "rust-toolchain.toml", "rust-toolchain"]),
        (Some("pytest"), &[".python-version", "requirements.txt", "poetry.lock", "uv.lock", "Pipfile.lock"]),
        (Some("go"), &["go.mod", "go.sum", "go.work", "go.work.sum"]),
        (Some("junit"), &[]),
        (None, &[]),
    ];
    let mut failures = Vec::new();
    for (runner, want) in rows {
        let got = pinning_for(&check(runner));
        if got != want {
            failures.push(format!("runner {runner:?}: got {got:?}, expected {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
