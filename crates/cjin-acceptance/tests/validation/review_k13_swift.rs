// codechi:test validation
//! The k13 review's Swift items met through the `cjin` command, on small Swift packages indexed by Ting.

use super::fixture::{checked, Repo};
use std::fs;
use std::process::Command;

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

const RUNNER: &str = "[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n\n\
    [[zone]]\nname = \"core\"\npaths = [\"Sources/Core\", \"Tests/CoreTests\"]\n";

/// The package of these cases: target Core, whose manifest lists its sources (the folder `Money`), and CoreTests,
/// which tests it; committed, and proved once when `proved`.
fn package(proved: bool) -> Repo {
    let repo = Repo::new(RUNNER);
    raw(&repo, ".gitignore", ".build/\n.swiftpm/\n");
    raw(&repo, "Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Store\",\n    \
        targets: [\n        .target(name: \"Core\", sources: [\"Money\"]),\n        .testTarget(name: \"CoreTests\", dependencies: [\"Core\"]),\n    ]\n)\n");
    raw(&repo, "Sources/Core/Money/Price.swift", "public func cents(_ dollars: Int) -> Int {\n    dollars * 100\n}\n");
    raw(&repo, "Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\n\
        final class PriceTests: XCTestCase {\n    func testCents() { XCTAssertEqual(cents(2), 200) }\n}\n");
    repo.commit();
    if proved {
        repo.json(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    }
    repo
}

/// What `cjin prove --plan` says now, after `git add -A`.
fn plan(repo: &Repo) -> String {
    repo.git(&["add", "-A"]);
    checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0)
}

/// k13 review, list one (`swift/lib.rs:114`, `package.rs:125`): what a Swift target is built from is SwiftPM's
/// membership, not its folder's names. Core lists its sources (`Money`), so a Swift file and a note added beside them
/// are no part of Core, and pick none of its tests; a source added inside `Money` picks them.
#[test]
fn a_file_swiftpm_does_not_build_picks_none_of_its_targets_tests() {
    let repo = package(true);
    raw(&repo, "Sources/Core/Draft.swift", "public func draft() -> Int {\n    1\n}\n");
    raw(&repo, "Sources/Core/notes.md", "rounding\n");
    let unbuilt = plan(&repo);
    assert!(!unbuilt.contains("CoreTests.PriceTests/testCents"), "a file SwiftPM does not build picked its target's tests: {unbuilt}");
    raw(&repo, "Sources/Core/Money/Round.swift", "public func round(_ cents: Int) -> Int {\n    cents / 100 * 100\n}\n");
    let member = plan(&repo);
    assert!(member.contains("CoreTests.PriceTests/testCents"), "a source added to Core picked nothing: {member}");
}

/// Every path under `dir`, relative to it.
fn paths(dir: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(at) = todo.pop() {
        for entry in fs::read_dir(&at).into_iter().flatten().flatten() {
            out.push(entry.path().strip_prefix(dir).unwrap().to_string_lossy().into_owned());
            if entry.path().is_dir() {
                todo.push(entry.path());
            }
        }
    }
    out.sort();
    out
}

/// k13 review, should fix (`verbs/remaining.rs`): `cjin new-test --print` on a Swift file only prints. It writes no
/// file and no folder, in the checkout (no SwiftPM build folder or state there, nothing git would see, ignored or
/// not) or in Jin's state; and what it prints puts the tests below the declaration line and says what becomes of a
/// test Ting cannot place (ruling 81), never that the listing is refused.
#[test]
fn new_test_print_on_a_swift_file_writes_nothing() {
    let repo = package(false);
    let state = repo.target.parent().unwrap().join("state");
    let status = || {
        let out = Command::new("git").current_dir(&repo.root).args(["status", "--porcelain", "--ignored", "--untracked-files=all"]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let (checkout, kept) = (status(), paths(&state));
    let printed = repo.text(&["new-test", "Tests/CoreTests/RoundTests.swift", "--level", "zut", "--print"], 0);
    assert!(printed.contains("SwiftPM builds it as part of test target CoreTests"), "{printed}");
    assert_eq!(status(), checkout, "new-test --print wrote in the checkout: {printed}");
    assert_eq!(paths(&state), kept, "new-test --print wrote in Jin's state: {printed}");
    assert!(!printed.contains("refuses a listing"), "obsolete placement guidance (ruling 81): {printed}");
    assert!(printed.contains("below the declaration line") && printed.contains("as a whole"), "{printed}");
}

/// k13 review, list one (`swift/lib.rs:114`, `package.rs:125`), for a target whose manifest lists no sources: what it
/// is built from is the sources and resources SwiftPM resolves, not every name in its folder. A note SwiftPM does not
/// build and a Swift file the manifest excludes, added to Core's folder, pick none of its tests; a source added there
/// picks them.
#[test]
fn a_file_added_to_a_default_target_that_swiftpm_does_not_build_picks_none_of_its_tests() {
    let repo = Repo::new(RUNNER);
    raw(&repo, ".gitignore", ".build/\n.swiftpm/\n");
    raw(&repo, "Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Store\",\n    \
        targets: [\n        .target(name: \"Core\", exclude: [\"Draft.swift\"]),\n        .testTarget(name: \"CoreTests\", dependencies: [\"Core\"]),\n    ]\n)\n");
    raw(&repo, "Sources/Core/Price.swift", "public func cents(_ dollars: Int) -> Int {\n    dollars * 100\n}\n");
    raw(&repo, "Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\n\
        final class PriceTests: XCTestCase {\n    func testCents() { XCTAssertEqual(cents(2), 200) }\n}\n");
    repo.commit();
    repo.json(&["prove", "--level", "zut", "--full", "--because", "first"], 0);
    raw(&repo, "Sources/Core/Draft.swift", "public func draft() -> Int {\n    1\n}\n");
    raw(&repo, "Sources/Core/notes.md", "rounding\n");
    let unbuilt = plan(&repo);
    assert!(!unbuilt.contains("CoreTests.PriceTests/testCents"), "a file SwiftPM does not build picked its target's tests: {unbuilt}");
    raw(&repo, "Sources/Core/Round.swift", "public func round(_ cents: Int) -> Int {\n    cents / 100 * 100\n}\n");
    let member = plan(&repo);
    assert!(member.contains("CoreTests.PriceTests/testCents"), "a source added to Core picked nothing: {member}");
}
