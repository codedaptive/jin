// codechi:test validation
//! The k12 review's Swift items and ruling 82 met through the `cjin` command, on small Swift packages indexed by Ting.

use super::fixture::{checked, Repo};
use super::report::test;
use std::fs;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

const RUNNER: &str = "[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n";

const LATTICE: &str = "sw:packages/libs/Lattice/Tests/LatticeTests/LTests.swift::LatticeTests.LTests/testL";

/// Ruling 82 (trial 3, refusal 1): one Swift package per runner root. The package at the top declares a target and a
/// test target whose folders lie in `packages/libs/Lattice`, which holds a `Package.swift` of its own that does not
/// build alone (it names a local package that is not there). `init` lists through the top manifest, and so does
/// `prove`: an edit runs the test, built through the top manifest, never through the nested one.
#[test]
fn r82_init_and_prove_use_the_manifest_at_the_runner_root_never_a_nested_one() {
    let repo = Repo::new(RUNNER);
    raw(&repo, ".gitignore", ".build/\n.swiftpm/\n");
    raw(&repo, "Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Top\",\n    \
        targets: [\n        .target(name: \"Lattice\", path: \"packages/libs/Lattice/Sources/Lattice\"),\n        \
        .testTarget(name: \"LatticeTests\", dependencies: [\"Lattice\"], path: \"packages/libs/Lattice/Tests/LatticeTests\"),\n    ]\n)\n");
    raw(&repo, "packages/libs/Lattice/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    \
        name: \"Lattice\",\n    dependencies: [.package(path: \"../NotThere\")],\n    targets: [.target(name: \"Lattice\"), \
        .testTarget(name: \"LatticeTests\", dependencies: [\"Lattice\"])]\n)\n");
    raw(&repo, "packages/libs/Lattice/Sources/Lattice/L.swift", "public func lattice() -> Int {\n    2\n}\n");
    raw(&repo, "packages/libs/Lattice/Tests/LatticeTests/LTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Lattice\n\n\
        final class LTests: XCTestCase {\n    func testL() { XCTAssertEqual(lattice(), 2) }\n}\n");
    repo.commit();
    repo.index();
    let drafted = repo.text(&["init"], 0);
    assert!(drafted.contains("cjin init wrote"), "{drafted}");
    repo.commit();
    let first = repo.json(&["prove", "--level", "zut", "--full", "--because", "the trial"], 0);
    assert_eq!(test(&first, LATTICE)["outcome"], "pass", "{first}");
    raw(&repo, "packages/libs/Lattice/Sources/Lattice/L.swift", "public func lattice() -> Int {\n    1 + 1\n}\n");
    let edited = repo.json(&["prove", "--level", "zut"], 0);
    assert_eq!(test(&edited, LATTICE)["outcome"], "pass", "{edited}");
    assert_eq!(test(&edited, LATTICE)["answered"], false, "{edited}");
}

const CORE: &str = "sw:Tests/CoreTests/PriceTests.swift::CoreTests.PriceTests/testCents";

/// The package of the membership cases: target Core takes every Swift file under `Sources/Core` except what is under
/// `Sources/Core/Notes`, which it excludes; CoreTests tests it.
fn excluding() -> Repo {
    let repo = Repo::new(&format!("{RUNNER}\n[[zone]]\nname = \"core\"\npaths = [\"Sources/Core\", \"Tests/CoreTests\"]\n"));
    raw(&repo, ".gitignore", ".build/\n.swiftpm/\n");
    raw(&repo, "Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Store\",\n    \
        targets: [\n        .target(name: \"Core\", exclude: [\"Notes\"]),\n        .testTarget(name: \"CoreTests\", dependencies: [\"Core\"]),\n    ]\n)\n");
    raw(&repo, "Sources/Core/Price.swift", "public func cents(_ dollars: Int) -> Int {\n    dollars * 100\n}\n");
    raw(&repo, "Sources/Core/Notes/prices.txt", "cents\n");
    raw(&repo, "Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\n\
        final class PriceTests: XCTestCase {\n    func testCents() { XCTAssertEqual(cents(2), 200) }\n}\n");
    repo.commit();
    repo.json(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    repo
}

/// k12 review, list one (`swift/lib.rs:182`, `procedure/select.rs:89`): SwiftPM takes a source from any folder under
/// its target's, so a source added in a new subfolder of Core picks the tests built from Core.
#[test]
fn a_swift_source_added_in_a_new_subfolder_of_a_target_picks_its_tests() {
    let repo = excluding();
    raw(&repo, "Sources/Core/Rounding/Round.swift", "public func round(_ cents: Int) -> Int {\n    cents / 100 * 100\n}\n");
    repo.git(&["add", "-A"]);
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0);
    assert!(plan.contains("CoreTests.PriceTests/testCents"), "a source in a new subfolder picked nothing: {plan}");
    let proved = repo.json(&["prove", "--level", "zut"], 0);
    assert_eq!(test(&proved, CORE)["answered"], false, "{proved}");
}

/// k12 review, list one: a file added under a path Core excludes is no source of Core, so it picks none of its tests.
#[test]
fn a_file_added_where_a_swift_target_excludes_it_picks_none_of_its_tests() {
    let repo = excluding();
    raw(&repo, "Sources/Core/Notes/rounding.txt", "round down\n");
    repo.git(&["add", "-A"]);
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0);
    assert!(!plan.contains("CoreTests.PriceTests/testCents"), "a file the target excludes picked its tests: {plan}");
}
