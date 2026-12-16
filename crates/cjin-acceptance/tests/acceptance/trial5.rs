// codechi:test rit
//! Trial 5 (TRIAL-5.md): each defect the tester met, done again on a small repository of the same kind.

use super::fixture::{checked, Repo};
use std::fs;

fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Item 1: moot-semantics' zit call under `--within`, where k15 ran each of a file's 76 tests in a `swift test` of its
/// own. A file's new tests, with no stored duration, run in one process, and nothing is left running.
#[test]
fn item_1_a_swift_files_tests_run_in_one_process_under_within() {
    let repo = Repo::new("[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n\n[[zone]]\nname = \"core\"\npaths = [\"Sources/Core\", \"Tests\"]\n");
    repo.write(".gitignore", ".build/\n.swiftpm/\n");
    repo.write("Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Grouped\",\n    targets: [\n        \
        .target(name: \"Core\"),\n        .testTarget(name: \"CoreTests\", dependencies: [\"Core\"]),\n    ]\n)\n");
    repo.write("Sources/Core/Math.swift", "public func add(_ a: Int, _ b: Int) -> Int { a + b }\n");
    repo.write("Tests/CoreTests/MathTests.swift", "// codechi:test zut\nimport Testing\n@testable import Core\n\n\
        @Test func one() { #expect(add(1, 2) == 3) }\n\
        @Test func two() { #expect(add(2, 3) == 5) }\n\
        @Test func three() { #expect(add(3, 4) == 7) }\n\
        @Test func four() { #expect(add(4, 5) == 9) }\n");
    repo.commit();
    repo.index();
    repo.write("Sources/Core/Math.swift", "public func add(_ a: Int, _ b: Int) -> Int { b + a }\n");
    // 90 s < 4 * 30 s, so both untimed grouping and the bound-shorter-than-group-limit path are exercised.
    let out = checked(repo.cjin(&["prove", "--level", "zut", "--within", "90s", "--base", "HEAD"]).output().unwrap(), 0);
    assert_eq!(out.lines().filter(|l| l.starts_with("ran pass")).count(), 4, "{out}");
    assert!(out.contains("; 1 test runs started in this invocation"), "the file's tests ran in more than one process: {out}");
    let home = repo.root.parent().unwrap().display().to_string();
    let ps = std::process::Command::new("ps").args(["-A", "-o", "pid=,command="]).output().unwrap();
    let left: Vec<String> = String::from_utf8_lossy(&ps.stdout).lines().filter(|l| l.contains(&home) && !l.contains("ccting")).map(String::from).collect();
    assert!(left.is_empty(), "{left:?}");
}

/// Item 2: moot-core's `PassageViewsTests.swift`, whose tests Ting cannot place, in a target whose other file declares
/// zit. `init --undeclared` gives its line at zut; once it is added, `prove` runs its tests at zut. On k15 they were left
/// out as "different levels (zit, zut)".
#[test]
fn item_2_a_declared_file_decides_the_level_of_its_tests_ting_cannot_place() {
    let config = "[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n\n[[zone]]\nname = \"core\"\npaths = [\"Sources/Core\", \"Tests/CoreTests\"]\n\n\
        [[zone]]\nname = \"shop\"\npaths = [\"Sources/Shop\", \"Tests/ShopTests\", \"Tests/ViewTests\"]\n";
    let repo = super::swift::package(config);
    let manifest = fs::read_to_string(repo.root.join("Package.swift")).unwrap();
    raw(&repo, "Package.swift", &manifest.replace(
        "        .testTarget(name: \"StoreTests\"",
        "        .testTarget(name: \"ViewTests\", dependencies: [\"Shop\"]),\n        .testTarget(name: \"StoreTests\"",
    ));
    raw(&repo, "Tests/ViewTests/LevelTests.swift", "// codechi:test zit\nimport XCTest\n@testable import Shop\n\n\
        final class LevelTests: XCTestCase {\n    func testTotal() { XCTAssertEqual(total([1, 2]), 300) }\n}\n");
    let passages = super::trial3::PASSAGES.trim_start_matches("// codechi:test zut\n");
    raw(&repo, "Tests/ViewTests/PassageTests.swift", passages);
    repo.commit();
    repo.index();
    let out = repo.cjin(&["init", "--undeclared"]).output().unwrap();
    let lines = String::from_utf8_lossy(&out.stdout).to_string();
    let said = checked(out, 0);
    assert!(lines.contains("Tests/ViewTests/PassageTests.swift\t// codechi:test zut"), "{said}");
    raw(&repo, "Tests/ViewTests/PassageTests.swift", &format!("// codechi:test zut\n{passages}"));
    repo.write("Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.map { cents($0) }.reduce(0, +)\n}\n");
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(!plan.contains("different levels"), "{plan}");
    assert!(plan.contains("Tests/ViewTests/PassageTests.swift"), "{plan}");
    let run = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(!run.contains("different levels"), "{run}");
    for name in ["PassageTests/explicitFirst()", "PassageTests/sampleKept()"] {
        assert!(run.lines().any(|l| l.starts_with("ran pass") && l.contains(name)), "{name}: {run}");
    }
    assert!(!run.lines().any(|l| l.starts_with("ran") && l.contains("LevelTests")), "{run}");
    // After a proof has persisted holders, a subsequent `--plan` still places the unplaced tests at zut.
    repo.write("Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.reduce(0) { $0 + cents($1) }\n}\n");
    let plan2 = checked(repo.cjin(&["prove", "--level", "zut", "--plan", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(!plan2.contains("different levels"), "{plan2}");
    assert!(plan2.contains("PassageTests/explicitFirst()"), "{plan2}");
    let zit = checked(repo.cjin(&["prove", "--level", "zit", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(!zit.contains("different levels"), "{zit}");
    assert!(zit.lines().any(|l| l.starts_with("ran pass") && l.contains("LevelTests")), "{zit}");
}

/// Item 3 (ruling 27): on ting and moot-semantics, a plan made right after an edit, before Ting's index caught up, was
/// not refused. Both a plan and a proof made right after an edit are refused with Ting's reason and the fix; once synced,
/// the proof runs.
#[test]
fn item_3_a_plan_or_proof_right_after_an_edit_is_refused_until_ting_catches_up() {
    let repo = Repo::new("[[runner]]\nname='py'\nkind='pytest'\nprogram='/opt/homebrew/bin/python3'\nroots=['tests']\n\n[[zone]]\nname='shop'\npaths=['shop', 'tests']\n");
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "shop/__init__.py", "");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    repo.write("tests/test_cart.py", "from shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    repo.commit();
    repo.index();
    let unsynced = |args: &[&str]| {
        let mut cmd = repo.cjin(&[]);
        cmd.args(args).output().unwrap()
    };
    for (n, args) in [&["prove", "--level", "zut", "--plan", "--base", "HEAD"][..], &["prove", "--level", "zut", "--base", "HEAD"]].iter().enumerate() {
        if n > 0 {
            repo.index();
        }
        raw(&repo, "shop/cart.py", &format!("def total(prices):\n    return sum(prices) + {n} - {n}\n"));
        let out = checked(unsynced(args), 3);
        assert!(out.contains("Ting's answer cannot be used (")
            && (out.contains("stale:") || out.contains("incomplete-index:"))
            && out.contains("Run ccting sync"), "{out}");
    }
    let out = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(out.lines().any(|l| l.starts_with("ran pass") && l.contains("test_total")), "{out}");
}

/// Item 4 (ruling 90): lattice-lib, a crate whose tests folder holds fixtures and helpers beside its test files; `init`'s
/// split example put `rust/src` and `rust/tests` in two zones.
#[test]
fn item_4_the_split_example_never_separates_a_crate_from_its_tests_folder() {
    let repo = Repo::cargo(&["lattice-lib/rust"], "");
    raw(&repo, "lattice-lib/rust/src/lib.rs", "pub fn meet(a: u8, b: u8) -> u8 {\n    a & b\n}\n");
    repo.write("lattice-lib/rust/tests/check.rs", "mod common;\n\n#[test]\nfn meets() {\n    assert_eq!(rust::meet(3, common::ONE), 1);\n}\n");
    raw(&repo, "lattice-lib/rust/tests/common/mod.rs", "pub const ONE: u8 = 1;\n");
    raw(&repo, "lattice-lib/rust/tests/fixtures/sample.json", "{\"a\": 1}\n");
    repo.commit();
    repo.index();
    let first = checked(repo.cjin(&["init"]).output().unwrap(), 0);
    let again = checked(repo.cjin(&["init"]).output().unwrap(), 0);
    for text in [&first, &again] {
        assert!(!text.contains("by its folders") && !text.contains("by its paths"), "the split example separates the crate from its tests: {text}");
    }
}
