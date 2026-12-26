// codechi:test rit
//! `cjin new-test` (ruling 44) in a scratch repository with one zone, `store`, and a cargo, a pytest and a swift runner.
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use scratch_ting::ScratchTing;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Scratch(tempfile::TempDir, ScratchTing);

impl Scratch {
    fn new() -> Scratch {
        let dir = tempfile::tempdir().unwrap();
        let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\
            [[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates/store\"]\n\
            [[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"crates/store\", \"e2e\"]\n\
            [[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\"crates/store\"]\n\
            [[zone]]\nname = \"store\"\npaths = [\"crates/store\"]\n";
        std::fs::write(dir.path().join("jin.toml"), config).unwrap();
        for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
            assert!(Command::new("git").current_dir(dir.path()).args(args).status().unwrap().success());
        }
        let ting = ScratchTing::new();
        ting.write_wrapper("#!/bin/sh\nexit 2\n", "@echo off\r\nexit /b 2\r\n");
        Scratch(dir, ting)
    }

    fn top(&self) -> PathBuf {
        self.0.path().to_path_buf()
    }

    fn new_test(&self, args: &[&str]) -> Output {
        self.1.cjin().current_dir(self.0.path()).env("CCTING_STATE_DIR", self.1.wrapper().parent().unwrap().parent().unwrap().join("ting")).arg("new-test").args(args).output().unwrap()
    }
}

fn text(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn read(top: &Path, file: &str) -> String {
    std::fs::read_to_string(top.join(file)).unwrap()
}

#[test]
fn r44_creates_the_file_with_its_declaration_in_each_language() {
    let scratch = Scratch::new();
    for (file, line, step) in [
        ("crates/store/tests/receipts.rs", "// codechi:test zut", "as a test target of its own"),
        ("crates/store/src/receipts/tests.rs", "// codechi:test zut", "`#[cfg(test)] mod tests;`"),
        ("crates/store/test_db.py", "# codechi:test zut", "functions named test_*"),
        ("crates/store/Tests/StoreTests/ReceiptTests.swift", "// codechi:test zut", "XCTestCase"),
    ] {
        let out = scratch.new_test(&[file, "--level", "zut"]);
        assert_eq!(out.status.code(), Some(0), "{file}: {}", text(&out));
        assert_eq!(read(&scratch.top(), file), format!("{line}\n"), "{file}");
        let printed = text(&out);
        for expected in ["zone store", step, "then run: cjin prove --level zut --zone store"] {
            assert!(printed.contains(expected), "{file}: {expected}: {printed}");
        }
    }
}

#[test]
fn r44_print_shows_the_line_and_the_placement_and_creates_nothing() {
    let scratch = Scratch::new();
    let out = scratch.new_test(&["crates/store/tests/receipts.rs", "--level", "zit", "--print"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let printed = text(&out);
    assert!(printed.contains("line:      // codechi:test zit"), "{printed}");
    assert!(printed.contains("placement: a zit test of zone store"), "{printed}");
    assert!(printed.contains("nothing was created"), "{printed}");
    assert!(!scratch.top().join("crates/store/tests").exists());
}

#[test]
fn r44_existing_file_is_a_file_exists_fault_and_is_unchanged() {
    let scratch = Scratch::new();
    let file = "crates/store/test_old.py";
    std::fs::create_dir_all(scratch.top().join("crates/store")).unwrap();
    std::fs::write(scratch.top().join(file), "def test_old(): pass\n").unwrap();
    let out = scratch.new_test(&[file, "--level", "zut"]);
    assert_eq!(out.status.code(), Some(4), "{}", text(&out));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.lines().last().unwrap().contains("tool fault: file-exists;"), "{stderr}");
    assert!(text(&out).contains("# codechi:test zut"), "the line to add is not given: {}", text(&out));
    assert_eq!(read(&scratch.top(), file), "def test_old(): pass\n");
}

#[test]
fn r44_a_level_jin_toml_does_not_list_is_an_unknown_level_fault() {
    let scratch = Scratch::new();
    let out = scratch.new_test(&["crates/store/test_x.py", "--level", "unit"]);
    assert_eq!(out.status.code(), Some(4), "{}", text(&out));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.lines().last().unwrap().contains("tool fault: unknown-level;"), "{stderr}");
    assert!(text(&out).contains("levels: zut, zit, rit"), "{}", text(&out));
    assert!(!scratch.top().join("crates/store/test_x.py").exists());
}

#[test]
fn r44_a_zone_level_needs_a_zone_and_a_level_above_the_zones_does_not() {
    let scratch = Scratch::new();
    let out = scratch.new_test(&["e2e/test_flow.py", "--level", "zut"]);
    assert_eq!(out.status.code(), Some(4), "{}", text(&out));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.lines().last().unwrap().contains("tool fault: no-zone;"), "{stderr}");
    assert!(text(&out).contains("lies in no zone"), "{}", text(&out));
    assert!(!scratch.top().join("e2e/test_flow.py").exists());
    let out = scratch.new_test(&["e2e/test_flow.py", "--level", "rit"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(read(&scratch.top(), "e2e/test_flow.py"), "# codechi:test rit\n");
    assert!(text(&out).contains("belongs to the repository node"), "{}", text(&out));
    assert!(text(&out).contains("then run: cjin prove --level rit\n"), "{}", text(&out));
}

#[test]
fn r44_names_a_folder_no_runner_looks_in() {
    let scratch = Scratch::new();
    let out = scratch.new_test(&["tools/check_test.py", "--level", "rit", "--print"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(text(&out).contains("No runner of jin.toml looks in tools/"), "{}", text(&out));
}

#[test]
fn r44_tells_the_reader_to_track_the_new_file() {
    let scratch = Scratch::new();
    let out = scratch.new_test(&["crates/store/test_db.py", "--level", "zut"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(text(&out).contains("Track it: git add crates/store/test_db.py."), "{}", text(&out));
}

#[cfg(unix)]
#[test]
fn r44_linked_folders_leading_away_are_internal_faults() {
    let scratch = Scratch::new();
    let outside = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(scratch.top().join("crates/store")).unwrap();
    std::os::unix::fs::symlink(outside.path(), scratch.top().join("crates/store/linked")).unwrap();
    let out = scratch.new_test(&["crates/store/linked/test_x.py", "--level", "zut"]);
    assert_eq!(out.status.code(), Some(4), "{}", text(&out));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.lines().last().unwrap().contains("tool fault: internal;"), "{stderr}");
    assert!(text(&out).contains("outside the repository"), "{}", text(&out));
    assert!(!outside.path().join("test_x.py").exists(), "the file was written outside the repository");
    std::fs::create_dir_all(scratch.top().join("e2e")).unwrap();
    std::os::unix::fs::symlink("../crates/store", scratch.top().join("e2e/store")).unwrap();
    let out = scratch.new_test(&["e2e/store/test_y.py", "--level", "rit"]);
    assert_eq!(out.status.code(), Some(4), "{}", text(&out));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.lines().last().unwrap().contains("tool fault: internal;"), "{stderr}");
    assert!(text(&out).contains("would be written at crates/store/test_y.py (zone store), not where its path says (no zone)"), "{}", text(&out));
    assert!(!scratch.top().join("crates/store/test_y.py").exists());
}

#[test]
fn a_swift_test_file_is_checked_against_the_test_targets_its_package_declares() {
    let scratch = Scratch::new();
    std::fs::create_dir_all(scratch.top().join("crates/store/Sources/Store")).unwrap();
    std::fs::write(scratch.top().join("crates/store/Sources/Store/Store.swift"), "public let store = 1\n").unwrap();
    std::fs::write(scratch.top().join("crates/store/Package.swift"), "// swift-tools-version:5.9\nimport PackageDescription\n\n\
        let package = Package(name: \"Store\", targets: [.target(name: \"Store\"), \
        .testTarget(name: \"StoreTests\", dependencies: [\"Store\"], path: \"checks/StoreTests\")])\n").unwrap();
    let placed = scratch.new_test(&["crates/store/checks/StoreTests/ReceiptTests.swift", "--level", "zut", "--print"]);
    let printed = text(&placed);
    assert!(printed.contains("part of test target StoreTests (crates/store/checks/StoreTests)"), "{printed}");
    assert!(printed.contains("Jin asks Ting where each test SwiftPM lists is declared"), "{printed}");
    assert!(printed.contains("class ReceiptTests: XCTestCase"), "{printed}");
    let astray = scratch.new_test(&["crates/store/Tests/StoreTests/ReceiptTests.swift", "--level", "zut", "--print"]);
    let printed = text(&astray);
    assert!(printed.contains("Move it into a test target's folder") && printed.contains("StoreTests in crates/store/checks/StoreTests/"),
        "a folder named Tests/<Target> was taken for a test target its package does not declare: {printed}");
    assert!(!scratch.top().join("crates/store/.build").exists(), "SwiftPM wrote into the checkout");
}

/// Item 6 (the k10 review): `new-test` places a Swift test file only where SwiftPM takes a test target's sources from:
/// never in a folder the target's manifest excludes, nor outside the sources it lists.
#[test]
fn a_swift_test_file_is_never_placed_where_its_target_excludes_it() {
    let scratch = Scratch::new();
    std::fs::create_dir_all(scratch.top().join("crates/store/Sources/Store")).unwrap();
    std::fs::write(scratch.top().join("crates/store/Sources/Store/Store.swift"), "public let store = 1\n").unwrap();
    std::fs::write(scratch.top().join("crates/store/Package.swift"), "// swift-tools-version:5.9\nimport PackageDescription\n\n\
        let package = Package(name: \"Store\", targets: [.target(name: \"Store\"), \
        .testTarget(name: \"StoreTests\", dependencies: [\"Store\"], exclude: [\"Old\"]), \
        .testTarget(name: \"ListedTests\", dependencies: [\"Store\"], sources: [\"Kept\"])])\n").unwrap();
    for (file, word) in [("crates/store/Tests/StoreTests/Old/ReceiptTests.swift", "excludes it"),
        ("crates/store/Tests/ListedTests/Loose/ReceiptTests.swift", "lists that target's sources")] {
        let printed = text(&scratch.new_test(&[file, "--level", "zut", "--print"]));
        assert!(!printed.contains("SwiftPM builds it as part of test target"), "{file} was placed where SwiftPM never builds it: {printed}");
        assert!(printed.contains(word), "{printed}");
    }
    let kept = text(&scratch.new_test(&["crates/store/Tests/ListedTests/Kept/ReceiptTests.swift", "--level", "zut", "--print"]));
    assert!(kept.contains("part of test target ListedTests"), "{kept}");
}
