use super::support::{check, shell, TempDir};
use checks::{Check, Cover, Kind};
use receipts::Verdict;
use runners::cover::read_covered_code;
use std::fs;

pub(super) fn workspace() -> (TempDir, Check) {
    let dir = TempDir::new();
    fs::write(dir.path("Cargo.toml"), "[workspace]\nmembers = [\"crates/*\"]\n[workspace.dependencies]\nmid = { path = \"crates/mid\" }\n").unwrap();
    fs::write(dir.path("README.md"), "before\n").unwrap();
    fs::write(dir.path("jin.toml"), "# root check\n").unwrap();
    for (name, dependencies) in [
        ("app", "[dependencies]\nmid = { workspace = true }\n"),
        ("mid", "[dependencies]\nleaf = { path = \"../leaf\" }\n"),
        ("leaf", ""),
        ("other", ""),
    ] {
        fs::create_dir_all(dir.path(&format!("crates/{name}/src"))).unwrap();
        fs::write(dir.path(&format!("crates/{name}/Cargo.toml")),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{dependencies}")).unwrap();
        fs::write(dir.path(&format!("crates/{name}/src/lib.rs")), "// before\n").unwrap();
    }
    fs::write(dir.path("crates/app/jin.toml"), "# app check\n").unwrap();
    let mut check = check(Kind::Command, Some("cargo"), &shell("true", "exit 0"));
    check.cover = Cover::Package(None);
    check.file = "crates/app/jin.toml".into();
    (dir, check)
}

macro_rules! hash_edit_cases {
    ($( $name:ident: $path:literal => $changed:literal ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let (dir, check) = workspace();
                let before = read_covered_code(&check, &dir.path("")).unwrap().hash;
                fs::write(dir.path($path), "// after\n").unwrap();
                let after = read_covered_code(&check, &dir.path("")).unwrap().hash;
                assert_eq!(before != after, $changed, "edit to {}", $path);
            }
        )+
    };
}

hash_edit_cases! {
    req3_package_unrelated_edit: "crates/other/src/lib.rs" => false,
    req3_package_readme_edit: "README.md" => false,
    req3_package_transitive_dependency_edit: "crates/leaf/src/lib.rs" => true,
    req3_package_top_level_file: "build.txt" => true,
}

#[test]
fn covered_code_and_package_in_returns_the_hashed_cover() {
    let (dir, mut check) = workspace();
    let folder = runners::cover::read_folder(&dir.path("")).unwrap();
    let (covered, paths) = runners::cover::covered_code_and_package_in(&folder, &check).unwrap();
    assert_eq!(paths, ["Cargo.toml", "crates/app", "crates/leaf", "crates/mid"]);
    assert_eq!(covered, runners::cover::covered_code_in(&folder, &check).unwrap());

    for (path, changes_hash) in [
        ("Cargo.toml", true),
        ("crates/app/src/lib.rs", true),
        ("crates/leaf/src/lib.rs", true),
        ("crates/mid/src/lib.rs", true),
        ("crates/other/src/lib.rs", false),
    ] {
        let original = fs::read(dir.path(path)).unwrap();
        let mut edited = original.clone();
        edited.extend_from_slice(b"\n# changed\n");
        fs::write(dir.path(path), edited).unwrap();
        let reread = runners::cover::read_folder(&dir.path("")).unwrap();
        let (after, after_paths) = runners::cover::covered_code_and_package_in(&reread, &check).unwrap();
        assert_eq!(after_paths, paths, "{path}");
        assert_eq!(after.hash != covered.hash, changes_hash, "{path}");
        assert_eq!(after, runners::cover::covered_code_in(&reread, &check).unwrap(), "{path}");
        fs::write(dir.path(path), original).unwrap();
    }

    for cover in [Cover::Repository, Cover::Paths(vec!["crates/app".into()])] {
        check.cover = cover;
        let (covered, paths) = runners::covered_code_and_package_in(&folder, &check).unwrap();
        assert!(paths.is_empty());
        assert_eq!(covered, runners::cover::covered_code_in(&folder, &check).unwrap());
        if matches!(check.cover, Cover::Repository) {
            let rules = receipts::CoverRules { ignore: check.ignore.clone(), also: check.also.clone() };
            assert_eq!(covered.hash, receipts::code_hash(&covered.entries, &rules));
        }
    }
}

#[test]
fn req3_package_named_matches_folder() {
    let (dir, mut check) = workspace();
    let folder_hash = read_covered_code(&check, &dir.path("")).unwrap().hash;
    check.cover = Cover::Package(Some("app".into()));
    check.file = "jin.toml".into();
    let named_hash = read_covered_code(&check, &dir.path("")).unwrap().hash;
    assert_eq!(named_hash, folder_hash);
}

#[test]
fn req3_package_missing_is_error() {
    let (dir, mut check) = workspace();
    check.cover = Cover::Package(Some("nope".into()));
    assert!(read_covered_code(&check, &dir.path("")).is_err());
}

#[test]
fn req3_package_missing_run_is_broken() {
    let (dir, mut check) = workspace();
    check.cover = Cover::Package(Some("nope".into()));
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
}
