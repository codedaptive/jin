use super::covered_and_key::covered_and_key;
use crate::integration::scratch_repo::Scratch;
use checks::{Check, CheckIndex, Cover, Kind};

/// A committed cargo workspace where `pa` depends on `pb` by path and `pc` stands alone, `pa`'s manifest being
/// `pa_manifest`.
fn workspace(pa_manifest: &str) -> Scratch {
    let repo = Scratch::repo();
    repo.write("Cargo.lock", "lock\n");
    repo.write("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    repo.write("crates/a/Cargo.toml", pa_manifest);
    repo.write("crates/b/Cargo.toml", "[package]\nname = \"pb\"\n");
    repo.write("crates/c/Cargo.toml", "[package]\nname = \"pc\"\n");
    for dir in ["a", "b", "c"] {
        repo.write(&format!("crates/{dir}/src/lib.rs"), dir);
    }
    repo.add(".");
    let output = repo.git(&["-c", "user.name=zut", "-c", "user.email=zut@example.invalid", "commit", "-q", "-m", "w"]);
    assert_eq!(output.code, Some(0), "{output:?}");
    repo
}

/// A row: its name, the check, the manifest of `pa`, whether the folder is read before the call, and the package
/// paths, or a part of the error.
type Row<'a> = (&'a str, Check, &'a str, bool, Result<Option<Vec<&'a str>>, &'a str>);

#[test]
fn covered_and_key_works_out_the_package_paths_from_one_folder_read() {
    let check = |cover| Check {
        runner: Some("cargo".into()),
        ..Check::new("pa".into(), "jin.toml".into(), vec!["cargo".into(), "test".into()], Kind::Test, cover)
    };
    let package = check(Cover::Package(Some("pa".into())));
    let pa = "[package]\nname = \"pa\"\n[dependencies]\npb = { path = \"../b\" }\n";
    let paths = vec!["Cargo.lock", "Cargo.toml", "crates/a", "crates/b"];
    let rows: Vec<Row> = vec![
        ("a package: pa, its path dependency pb and the top files", package.clone(), pa, true, Ok(Some(paths.clone()))),
        ("a package, the folder read in the call", package.clone(), pa, false, Ok(Some(paths))),
        ("a paths cover has no package paths", check(Cover::Paths(vec!["crates/a".into()])), pa, true, Ok(None)),
        ("an unreadable manifest breaks the check", package, "[package\n", true, Err("crates/a/Cargo.toml is not valid TOML")),
    ];
    let mut failures = Vec::new();
    for (name, check, manifest, read_before, expected) in rows {
        let repo = workspace(manifest);
        let before = read_before.then(|| runners::read_folder(&repo.0).unwrap());
        match (covered_and_key(&check, &CheckIndex::new(&[]), &repo.0, before), expected) {
            (Ok(keyed), Ok(want)) => {
                let got = keyed.package.as_ref().map(|paths| paths.iter().map(String::as_str).collect::<Vec<_>>());
                if got != want || keyed.key.code != keyed.covered.hash {
                    failures.push(format!("{name}: got {got:?} keyed {} over {}, expected {want:?}", keyed.key.code, keyed.covered.hash));
                }
            }
            (Err(why), Err(part)) if why.contains(part) => {}
            (Ok(keyed), Err(part)) => failures.push(format!("{name}: got {:?}, expected an error {part}", keyed.package)),
            (Err(why), expected) => failures.push(format!("{name}: got {why}, expected {expected:?}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
