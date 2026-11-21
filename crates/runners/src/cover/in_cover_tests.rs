use checks::Cover;

use super::cover_check::cover_check;
use super::in_cover::in_cover;

fn paths(list: &[&str]) -> Cover {
    Cover::Paths(list.iter().map(|p| (*p).to_owned()).collect())
}

#[test]
fn the_repository_cover_covers_every_path() {
    let check = cover_check(Cover::Repository, None);
    for path in ["README", "src/a.rs", "deep/er/x"] {
        assert!(in_cover(path, &check, &[]), "{path}");
    }
}

#[test]
fn a_package_cover_covers_its_package_paths_also_starts_and_pins() {
    let package = ["crates/core".to_owned(), "Cargo.toml".to_owned()];
    let mut check = cover_check(Cover::Package(Some("core".into())), Some("cargo"));
    check.also = vec!["fixtures".into()];
    check.starts = Some("scripts/test.sh".into());
    let rows = [
        ("crates/core/src/lib.rs", true),
        ("Cargo.toml", true),
        ("Cargo.lock", true),
        ("fixtures/a.json", true),
        ("scripts/test.sh", true),
        ("crates/corex/src/lib.rs", false),
        ("crates/other/src/lib.rs", false),
        ("README.md", false),
    ];
    let failures: Vec<&str> =
        rows.iter().filter(|(path, want)| in_cover(path, &check, &package) != *want).map(|(path, _)| *path).collect();
    assert!(failures.is_empty(), "{failures:?}");
    let top = cover_check(Cover::Package(Some("app".into())), Some("cargo"));
    for path in ["README", "a/b/c"] {
        assert!(in_cover(path, &top, &[".".to_owned()]), "a package at the top covers {path}");
    }
}

#[test]
fn repository_and_path_covers_ignore_the_package_paths() {
    let package = ["crates/core".to_owned()];
    assert!(in_cover("README", &cover_check(Cover::Repository, None), &package));
    assert!(!in_cover("crates/core/a.rs", &cover_check(paths(&["src"]), None), &package));
}

#[test]
fn the_results_file_is_never_covered() {
    let package = ["out".to_owned()];
    for cover in [Cover::Repository, Cover::Package(None), paths(&["out"])] {
        let mut check = cover_check(cover, None);
        check.results = Some("out/results.xml".into());
        assert!(!in_cover("out/results.xml", &check, &package));
        assert!(in_cover("out/other.xml", &check, &package));
    }
}

#[test]
fn a_path_cover_covers_the_path_and_under_it_on_a_slash_boundary() {
    let check = cover_check(paths(&["src", "docs/"]), None);
    assert!(in_cover("src", &check, &[]));
    assert!(in_cover("src/a.rs", &check, &[]));
    assert!(in_cover("docs/x.md", &check, &[]));
    assert!(!in_cover("srcx", &check, &[]));
    assert!(!in_cover("srcx/a.rs", &check, &[]));
    assert!(!in_cover("README", &check, &[]));
}

#[test]
fn an_empty_or_dot_path_covers_the_whole_repository() {
    for whole in ["", "."] {
        let check = cover_check(paths(&[whole]), None);
        assert!(in_cover("README", &check, &[]), "{whole:?}");
        assert!(in_cover("a/b/c", &check, &[]), "{whole:?}");
    }
}

#[test]
fn also_paths_are_covered_with_a_path_cover() {
    let mut check = cover_check(paths(&["src"]), None);
    check.also = vec!["fixtures".into()];
    assert!(in_cover("fixtures/a.json", &check, &[]));
    assert!(!in_cover("fixturesx/a.json", &check, &[]));
}

#[test]
fn the_started_file_is_covered_and_only_it() {
    let mut check = cover_check(paths(&["src"]), None);
    check.starts = Some("scripts/test.sh".into());
    assert!(in_cover("scripts/test.sh", &check, &[]));
    assert!(!in_cover("scripts/other.sh", &check, &[]));
}

#[test]
fn cargo_pinning_files_are_covered_for_a_cargo_check_only() {
    let cargo = cover_check(paths(&["src"]), Some("cargo"));
    let other = cover_check(paths(&["src"]), Some("junit"));
    let none = cover_check(paths(&["src"]), None);
    for pin in ["Cargo.lock", "rust-toolchain.toml", "rust-toolchain"] {
        assert!(in_cover(pin, &cargo, &[]), "{pin}");
        assert!(!in_cover(pin, &other, &[]), "{pin}");
        assert!(!in_cover(pin, &none, &[]), "{pin}");
    }
    assert!(!in_cover("sub/Cargo.lock", &cargo, &[]));
}
