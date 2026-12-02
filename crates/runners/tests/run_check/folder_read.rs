#![cfg(unix)]

use super::support::{check, shell, TempDir};
use checks::{Cover, Kind};
use std::fs;
use std::process::Command;

#[test]
fn one_folder_read_serves_distinct_checks() {
    let dir = TempDir::new();
    fs::write(dir.path("Cargo.toml"), "[workspace]\nmembers = [\"crates/*\"]\n").unwrap();
    fs::write(dir.path("README.md"), "workspace\n").unwrap();
    for (name, dependencies) in [
        ("app", "[dependencies]\nmid = { path = \"../mid\" }\n"),
        ("mid", "[dependencies]\nleaf = { path = \"../leaf\" }\n"),
        ("leaf", ""),
        ("other", ""),
    ] {
        fs::create_dir_all(dir.path(&format!("crates/{name}/src"))).unwrap();
        fs::write(
            dir.path(&format!("crates/{name}/Cargo.toml")),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{dependencies}"),
        ).unwrap();
        fs::write(dir.path(&format!("crates/{name}/src/lib.rs")), format!("// {name}\n")).unwrap();
    }
    fs::write(dir.path("crates/app/jin.toml"), "# app check\n").unwrap();
    for args in [
        vec!["add", "."],
        vec!["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "initial"],
        vec!["update-index", "--skip-worktree", "--", "crates/leaf/src/lib.rs"],
    ] {
        assert!(Command::new("git").args(args).current_dir(dir.path("")).status().unwrap().success());
    }
    fs::remove_file(dir.path("crates/leaf/src/lib.rs")).unwrap();

    let mut package = check(Kind::Command, Some("cargo"), &shell("true", "exit 0"));
    package.file = "crates/app/jin.toml".into();
    let mut hashes = Vec::new();
    let folder = runners::cover::read_folder(&dir.path("")).unwrap();
    for (name, cover, fails) in [
        ("repository", Cover::Repository, false),
        ("app", Cover::Paths(vec!["crates/app".into()]), false),
        ("app sources", Cover::Paths(vec!["crates/app/src".into()]), false),
        ("package", Cover::Package(None), false),
        ("missing package", Cover::Package(Some("nope".into())), true),
    ] {
        let mut check = package.clone();
        check.cover = cover;
        let shared = runners::cover::covered_code_in(&folder, &check);
        assert_eq!(runners::cover::covered_hash_in(&folder, &check), shared.as_ref().map(|c| c.hash.clone()).map_err(Clone::clone), "{name}");
        let fresh = runners::cover::read_covered_code(&check, &dir.path(""));
        assert_eq!(shared, fresh, "{name}");
        if fails {
            assert!(shared.is_err(), "{name}: {shared:?}");
        } else {
            let covered = shared.unwrap_or_else(|err| panic!("{name}: {err}"));
            assert!(covered.entries.iter().any(|entry| entry.path == "crates/leaf/src/lib.rs"), "{name}");
            hashes.push(covered.hash);
        }
    }
    hashes.sort();
    hashes.dedup();
    assert_eq!(hashes.len(), 4, "resolving checks must have distinct hashes");
}
