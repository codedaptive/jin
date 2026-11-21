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
        assert!(in_cover(path, &check), "{path}");
    }
}

#[test]
fn a_package_cover_covers_every_path() {
    let check = cover_check(Cover::Package(Some("core".into())), Some("cargo"));
    for path in ["README", "crates/other/src/lib.rs"] {
        assert!(in_cover(path, &check), "{path}");
    }
}

#[test]
fn the_results_file_is_never_covered() {
    for cover in [Cover::Repository, Cover::Package(None), paths(&["out"])] {
        let mut check = cover_check(cover, None);
        check.results = Some("out/results.xml".into());
        assert!(!in_cover("out/results.xml", &check));
        assert!(in_cover("out/other.xml", &check));
    }
}

#[test]
fn a_path_cover_covers_the_path_and_under_it_on_a_slash_boundary() {
    let check = cover_check(paths(&["src", "docs/"]), None);
    assert!(in_cover("src", &check));
    assert!(in_cover("src/a.rs", &check));
    assert!(in_cover("docs/x.md", &check));
    assert!(!in_cover("srcx", &check));
    assert!(!in_cover("srcx/a.rs", &check));
    assert!(!in_cover("README", &check));
}

#[test]
fn an_empty_or_dot_path_covers_the_whole_repository() {
    for whole in ["", "."] {
        let check = cover_check(paths(&[whole]), None);
        assert!(in_cover("README", &check), "{whole:?}");
        assert!(in_cover("a/b/c", &check), "{whole:?}");
    }
}

#[test]
fn also_paths_are_covered_with_a_path_cover() {
    let mut check = cover_check(paths(&["src"]), None);
    check.also = vec!["fixtures".into()];
    assert!(in_cover("fixtures/a.json", &check));
    assert!(!in_cover("fixturesx/a.json", &check));
}

#[test]
fn the_started_file_is_covered_and_only_it() {
    let mut check = cover_check(paths(&["src"]), None);
    check.starts = Some("scripts/test.sh".into());
    assert!(in_cover("scripts/test.sh", &check));
    assert!(!in_cover("scripts/other.sh", &check));
}

#[test]
fn cargo_pinning_files_are_covered_for_a_cargo_check_only() {
    let cargo = cover_check(paths(&["src"]), Some("cargo"));
    let other = cover_check(paths(&["src"]), Some("junit"));
    let none = cover_check(paths(&["src"]), None);
    for pin in ["Cargo.lock", "rust-toolchain.toml", "rust-toolchain"] {
        assert!(in_cover(pin, &cargo), "{pin}");
        assert!(!in_cover(pin, &other), "{pin}");
        assert!(!in_cover(pin, &none), "{pin}");
    }
    assert!(!in_cover("sub/Cargo.lock", &cargo));
}
