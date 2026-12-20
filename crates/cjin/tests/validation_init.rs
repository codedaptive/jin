// codechi:test validation
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/commit_all.rs"]
mod commit_all;
#[path = "support/init.rs"]
mod init;
#[path = "support/init_command.rs"]
mod init_command;
#[path = "support/undeclared.rs"]
mod undeclared;
#[path = "support/write.rs"]
mod write;

use commit_all::commit_all;
use init::init;
use scratch_ting::ScratchTing;
use undeclared::undeclared;
use write::write;
use std::path::Path;
use std::process::{Command, Output};

fn swift_package(top: &Path) {
    write(top, "Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Store\",\n    targets: [\n        \
        .target(name: \"Core\"),\n        .target(name: \"Shop\", dependencies: [\"Core\"]),\n        .testTarget(name: \"CoreTests\", dependencies: [\"Core\"]),\n        \
        .testTarget(name: \"ShopTests\", dependencies: [\"Shop\"]),\n        .testTarget(name: \"StoreTests\", dependencies: [\"Core\", \"Shop\"]),\n    ]\n)\n");
    write(top, "Sources/Core/Price.swift", "public func cents(_ dollars: Int) -> Int {\n    dollars * 100\n}\n");
    write(top, "Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.map(cents).reduce(0, +)\n}\n");
    write(top, "Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\nfinal class PriceTests: XCTestCase {\n    func testCents() { XCTAssertEqual(cents(2), 200) }\n}\n");
    write(top, "Tests/ShopTests/CartTests.swift", "import Testing\n@testable import Shop\n\n@Test func totalAddsCents() { #expect(total([1, 2]) == 300) }\n");
    write(top, "Tests/StoreTests/CheckoutTests.swift", "import XCTest\nimport Core\nimport Shop\n\nfinal class CheckoutTests: XCTestCase {\n    func testCheckout() { XCTAssertEqual(total([3]), cents(3)) }\n}\n");
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n");
    std::fs::write(top.join(".gitignore"), ".ccting/\n.build/\n.swiftpm/\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
}

#[test]
fn init_drafts_a_zone_per_swift_library_target_places_each_test_target_and_lists_undeclared_files() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    swift_package(top);
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let out = init(top, &ting);
    let lines = undeclared(top, &ting);
    assert!(indexed.status.success(), "{indexed:?}");
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{text}{}", String::from_utf8_lossy(&out.stderr));
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    assert!(written.contains("name = \"Core\"\npaths = [\"Sources/Core\", \"Tests/CoreTests\"]"), "{written}");
    assert!(written.contains("name = \"Shop\"\npaths = [\"Sources/Shop\", \"Tests/ShopTests\"]"), "{written}");
    assert!(!written.contains("name = \"CoreTests\"") && !written.contains("Tests/StoreTests"), "{written}");
    assert!(text.contains("Tests/CoreTests sits beside the code and was measured to use only zone Core's code"), "{text}");
    assert!(text.contains("Tests/StoreTests/CheckoutTests.swift lies in no zone and uses zones Core, Shop: it is left outside the zones, a test above them (codechi:test rit)"), "{text}");
    assert!(text.contains("2 test files declare no level; cjin init --undeclared"), "{text}");
    assert_eq!(lines, "Tests/ShopTests/CartTests.swift\t// codechi:test zit\nTests/StoreTests/CheckoutTests.swift\t// codechi:test rit\n");
}

#[test]
fn r71_init_writes_the_runner_tables_it_detects_and_never_changes_existing_ones() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\"]\nresolver = \"2\"\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "crates/a/src/lib.rs", "pub fn one() -> u32 {\n    1\n}\n");
    write(top, "crates/a/tests/t.rs", "// codechi:test zut\n#[test]\nfn one() {\n    assert_eq!(a::one(), 1);\n}\n");
    std::fs::write(top.join(".gitignore"), ".ccting/\ntarget/\n").unwrap();
    commit_all(top);
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let first = init(top, &ting);
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap_or_default();
    let mine = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"mine\"\nkind = \"cargo\"\nroots = [\"crates/a\"]\n";
    write(top, "jin.toml", mine);
    let second = init(top, &ting);
    let kept = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let text = |out: &Output| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(first.status.code(), Some(0), "{}", text(&first));
    assert!(written.starts_with("levels = [\"zut\", \"zit\", \"rit\"]\n"), "{written}");
    assert!(written.contains("[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]"), "no cargo runner table: {written}");
    assert_eq!(second.status.code(), Some(0), "{}", text(&second));
    assert!(kept.starts_with(mine), "init changed the runner tables that existed: {kept}");
    assert!(!kept.contains("name = \"rs\""), "{kept}");
}
