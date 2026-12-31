// codechi:test validation
//! The k14 review's Swift items (REVIEW-k14.md, list one, items 4 to 7) through the `cjin` command; each fails on the
//! k14 code.

use super::fixture::{checked, Repo};
use super::on_path::on_path;
use super::stand_in::stand_in;
use super::swift::{package, ZONES};
use std::fs;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Item 4: a stored failure still answers once a folder SwiftPM takes nothing from is added inside the test target. On
/// k14 the folder's new list of names made the failure stale while selecting nothing, and the proof held, exit 0.
#[test]
fn item_4_a_folder_swiftpm_does_not_build_leaves_a_stored_failure_standing() {
    let repo = package(ZONES);
    raw(&repo, "Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.map(cents).reduce(1, +)\n}\n");
    repo.commit();
    checked(repo.cjin(&["prove", "--level", "zut", "--full", "--because", "first"]).output().unwrap(), 1);
    raw(&repo, "Tests/ShopTests/Notes/readme.md", "Notes on the tests.\n");
    let text = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 1);
    assert!(text.contains("totalAddsCents"), "{text}");
}

#[test]
fn item_5_a_new_source_is_not_hidden_by_a_file_swiftpm_does_not_build() {
    let repo = package(ZONES);
    repo.json(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    raw(&repo, "Tests/ShopTests/A/notes.md", "Notes.\n");
    raw(&repo, "Tests/ShopTests/B/Helper.swift", "func helper() -> Int { 1 }\n");
    repo.git(&["add", "Tests/ShopTests"]);
    let text = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(text.lines().any(|l| l.starts_with("ran pass") && l.contains("totalAddsCents")), "{text}");
}

#[test]
fn item_6_a_plan_never_runs_swiftpm() {
    let repo = package(ZONES);
    repo.json(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    raw(&repo, "Tests/ShopTests/Notes/readme.md", "Notes.\n");
    let dir = repo.root.parent().unwrap().join("logging-swift");
    let (_, log) = stand_in(&dir, "swift", &on_path("swift"), false);
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(std::iter::once(dir).chain(std::env::split_paths(&inherited))).unwrap();
    checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD", "--plan"]).env("PATH", path).output().unwrap(), 0);
    let calls = fs::read_to_string(&log).unwrap_or_default();
    assert!(calls.is_empty(), "the plan ran SwiftPM: {calls}");
}

#[test]
fn item_7_an_empty_declared_file_beside_tests_ting_cannot_place_is_named() {
    let repo = package(ZONES);
    raw(&repo, "Tests/ShopTests/PassageTests.swift", super::trial3::PASSAGES);
    repo.commit();
    repo.index();
    raw(&repo, "Tests/ShopTests/Empty.swift", "// codechi:test zut\nimport Foundation\n");
    let text = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(text.contains("Tests/ShopTests/Empty.swift declares level zut, but the runner lists no test in it"), "{text}");
    assert!(!text.contains("PassageTests.swift declares level zut, but"), "{text}");
}
