// codechi:test rit
use crate::scratch_ting::ScratchTing;
use crate::write::write;
use std::path::Path;
use std::process::{Command, Output};

use crate::commit_all::commit_all;
#[cfg(unix)]
use crate::file_bytes::file_bytes;
use crate::init_command::init_command;
#[cfg(unix)]
use crate::ready_ting;

fn init(top: &Path, ting: &ScratchTing) -> Output {
    init_command(top, ting).output().unwrap()
}

#[test]
fn r46_init_drafts_one_zone_per_package_and_says_which_to_merge_the_same_every_run() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\nresolver = \"2\"\n");
    write(top, "crates/b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "crates/b/src/lib.rs", "pub fn two() -> u32 {\n    2\n}\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nb = { path = \"../b\" }\n");
    write(top, "crates/a/src/lib.rs", "pub fn four() -> u32 {\n    b::two() * 2\n}\n");
    write(top, "crates/a/tests/t.rs", "// codechi:test zut\nuse b::two;\n\n#[test]\nfn doubles() {\n    assert_eq!(a::four(), two() * 2);\n}\n");
    write(top, "crates/b/tests/u.rs", "#[test]\nfn two() {\n    assert_eq!(b::two(), 2);\n}\n");
    let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates/a\", \"crates/b\"]\n";
    write(top, "jin.toml", config);
    std::fs::write(top.join(".gitignore"), ".ccting/\ntarget/\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(scratch_procs::git(top).args(args).status().unwrap().success());
    }
    let indexed = ting.call("init", top);
    let first = init(top, &ting);
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    let second = init(top, &ting);
    let third = init(top, &ting);
    let lines = undeclared(top, &ting);
    assert!(indexed.status.success(), "{indexed:?}");
    let text = |out: &Output| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(first.status.code(), Some(0), "{}", text(&first));
    assert!(written.starts_with(config), "init changed what jin.toml held: {written}");
    for table in ["[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]", "[[zone]]\nname = \"b\"\npaths = [\"crates/b\"]"] {
        assert!(written.contains(table), "{written}");
    }
    let report = text(&first);
    assert!(report.contains("cjin init wrote 2 zones"), "{report}");
    assert!(report.contains("1. a -> b: 2 of 3 files, 1 test"), "{report}");
    assert!(report.contains("1 test file of a uses b's code directly (crates/a/tests/t.rs)"), "{report}");
    assert!(!report.contains("Merge these"), "a test using another zone was advised as a merge (ruling 62): {report}");
    assert_eq!(std::fs::read_to_string(top.join("jin.toml")).unwrap(), written, "a second run changed the zones");
    assert!(text(&second).contains("jin.toml declares 2 zones; cjin init never changes a map that exists (ruling 65)."), "{}", text(&second));
    assert_eq!(text(&second), text(&third), "the same input gave another output");
    assert_eq!(lines, "crates/b/tests/u.rs\t// codechi:test zut\n", "only the undeclared file, at the level of what it uses");
}

#[test]
fn r46_a_test_files_measure_does_not_change_when_another_test_file_it_uses_is_placed() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/hooks/__init__.py", "");
    write(top, "src/hooks/guard.py", "def guard(words):\n    return list(words)\n");
    write(top, "tests/test_shell.py", "from hooks.guard import guard\n\n\ndef helper():\n    return 1\n\n\ndef test_guard():\n    assert guard('ab') == ['a', 'b']\n");
    write(top, "tests/test_store.py", "# codechi:test rit\nfrom test_shell import helper\n\n\ndef test_store():\n    assert helper() == 1\n");
    write(top, "conftest.py", "import sys, os\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'src'))\n");
    let config = |paths: &str| format!("levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n\n\
        [[zone]]\nname = \"hooks\"\npaths = [{paths}]\n");
    write(top, "jin.toml", &config("\"src/hooks\""));
    std::fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
    commit_all(top);
    let indexed = ting.call("init", top);
    let run = || ting.cjin().current_dir(top).arg("init").output().unwrap();
    let loose = run();
    write(top, "jin.toml", &config("\"src/hooks\", \"tests/test_shell.py\""));
    let placed = run();
    assert!(indexed.status.success(), "{indexed:?}");
    let text = |out: &Output| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(loose.status.code(), Some(0), "{}", text(&loose));
    assert_eq!(placed.status.code(), Some(0), "{}", text(&placed));
    assert!(text(&loose).contains("\n    hooks\ttests/test_shell.py\n"), "{}", text(&loose));
    let store = |out: &Output| String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.contains("tests/test_store.py")).map(String::from).collect::<Vec<_>>();
    assert_eq!(store(&loose), ["  tests/test_store.py, declared rit, lies in no zone and uses no zone's code that Ting or its package could measure: \
        it is left outside the zones, a test above them (codechi:test rit)."], "{}", text(&loose));
    assert_eq!(store(&placed), store(&loose), "placing tests/test_shell.py in zone hooks changed what tests/test_store.py was measured to use");
}

#[test]
fn r46_init_finds_a_python_package_beside_its_tests_folder_and_shows_every_build_unit() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/shop/__init__.py", "");
    write(top, "src/shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    write(top, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    write(top, "conftest.py", "import sys, os\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'src'))\n");
    let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n";
    write(top, "jin.toml", config);
    std::fs::write(top.join(".gitignore"), ".ccting/\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(scratch_procs::git(top).args(args).status().unwrap().success());
    }
    let indexed = ting.call("init", top);
    let out = init(top, &ting);
    assert!(indexed.status.success(), "{indexed:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{text}");
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    assert!(written.contains("[[zone]]\nname = \"shop\"\npaths = [\"src/shop\", \"tests\"]"), "ruling 90: the folder of the tests beside the code was not placed whole: {written}");
    assert!(text.contains("    shop (src/shop): in zone shop"), "{text}");
    assert!(text.contains("To split a zone"), "{text}");
}

/// A Swift package: library targets Core and Shop (Shop depends on Core), a test target each, and StoreTests using both.
pub(crate) fn swift_package(top: &Path) {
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
        assert!(scratch_procs::git(top).args(args).status().unwrap().success());
    }
}

#[test]
fn init_drafts_a_zone_per_swift_library_target_places_each_test_target_and_lists_undeclared_files() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    swift_package(top);
    let indexed = ting.call("init", top);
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

fn undeclared(top: &Path, ting: &ScratchTing) -> String {
    let out = init_command(top, ting).arg("--undeclared").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn init_takes_test_files_from_the_runners_listing_and_never_changes_a_zone_that_exists() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/shop/__init__.py", "");
    write(top, "src/shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    write(top, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    write(top, "tests/test_more.py", "from shop.cart import total\n\n\ndef test_none():\n    assert total([]) == 0\n");
    write(top, "tests/test_helpers.py", "from shop.cart import total\n\n\ndef doubled(prices):\n    return total(prices) * 2\n");
    write(top, "conftest.py", "import sys, os\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'src'))\n");
    let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n\n\
        [[zone]]\nname = \"shop\"\npaths = [\"src/shop\"]\n";
    write(top, "jin.toml", config);
    std::fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(scratch_procs::git(top).args(args).status().unwrap().success());
    }
    let indexed = ting.call("init", top);
    let run = |args: &[&str]| ting.cjin().current_dir(top).arg("init").args(args).output().unwrap();
    let out = run(&[]);
    let lines = run(&["--undeclared"]);
    assert!(indexed.status.success(), "{indexed:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert_eq!(std::fs::read_to_string(top.join("jin.toml")).unwrap(), config, "init changed a zone that existed: {text}");
    assert!(text.contains("\n    shop\ttests\n"), "ruling 90: {text}");
    assert_eq!(String::from_utf8_lossy(&lines.stdout), "tests/test_more.py\t# codechi:test rit\n",
        "a file holding no test was listed, or a test was missed: {}", String::from_utf8_lossy(&lines.stderr));
}

#[test]
fn init_reads_declared_and_unlisted_levels_from_test_files() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/shop/__init__.py", "");
    write(top, "src/shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    write(top, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    write(top, "tests/test_odd.py", "# codechi:test unit\nfrom shop.cart import total\n\n\ndef test_odd():\n    assert total([1]) == 1\n");
    write(top, "tests/test_more.py", "from shop.cart import total\n\n\ndef test_none():\n    assert total([]) == 0\n");
    write(top, "conftest.py", "import sys, os\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'src'))\n");
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n\n[[zone]]\nname = \"shop\"\npaths = [\"src/shop\"]\n");
    std::fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
    commit_all(top);
    let indexed = ting.call("init", top);
    assert!(indexed.status.success(), "{indexed:?}");
    let out = init_command(top, &ting).arg("--undeclared").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "tests/test_more.py\t# codechi:test rit\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("finding: tests/test_odd.py declares level unit, which jin.toml does not list (levels: zut, zit, rit), so it is read as no declaration and runs at every level its place allows. Declare one of: zut, zit, rit."), "{stderr}");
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
    let indexed = ting.call("init", top);
    let first = init(top, &ting);
    let written = std::fs::read_to_string(top.join(".code-chi/jin.toml")).unwrap_or_default();
    assert!(!top.join("jin.toml").exists());
    let mine = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"mine\"\nkind = \"cargo\"\nroots = [\"crates/a\"]\n";
    write(top, ".code-chi/jin.toml", mine);
    let second = init(top, &ting);
    let kept = std::fs::read_to_string(top.join(".code-chi/jin.toml")).unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let text = |out: &Output| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(first.status.code(), Some(0), "{}", text(&first));
    assert!(written.starts_with("levels = [\"zut\", \"zit\", \"rit\"]\n"), "{written}");
    assert!(written.contains("[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]"), "no cargo runner table: {written}");
    assert_eq!(second.status.code(), Some(0), "{}", text(&second));
    assert!(kept.starts_with(mine), "init changed the runner tables that existed: {kept}");
    assert!(!kept.contains("name = \"rs\""), "{kept}");
}

#[cfg(unix)]
#[test]
fn init_stops_with_exit_1_when_a_roots_tests_do_not_build() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "src/lib.rs", "pub fn one() -> i32 { 1 }\n");
    write(top, "tests/broken.rs", "#[test]\nfn does_not_build() {\n    let x: i32 = \"text\";\n}\n");
    write(top, ".gitignore", ".ccting/\ntarget/\n");
    commit_all(top);
    let indexed = ting.call("init", top);
    assert!(indexed.status.success(), "{indexed:?}");
    let out = init(top, &ting);
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("mismatched types"), "{text}");
    assert!(!text.contains("listing-incomplete") && !text.contains("tool fault:"), "{text}");
    assert!(!top.join("jin.toml").exists(), "{text}");
    assert!(!top.join(".code-chi/jin.toml").exists(), "{text}");
}

#[cfg(unix)]
#[test]
fn init_stops_with_exit_1_and_writes_nothing_when_a_cargo_roots_metadata_fails() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "bad/Cargo.toml", "[workspace\n");
    write(top, "good/Cargo.toml", "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n");
    write(top, "good/Cargo.lock", "version = 3\n\n[[package]]\nname = 'sample'\nversion = '0.1.0'\n");
    write(top, "good/src/lib.rs", "pub fn value() -> u8 { 1 }\n");
    write(top, "jin.toml", "levels=['zut','zit']\n[[runner]]\nname='rust'\nkind='cargo'\nroots=['bad','good']\n[[zone]]\nname='packages'\npaths=['bad','good']\n");
    write(top, ".gitignore", ".ccting/\ntarget/\n");
    commit_all(top);
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let before = file_bytes(top, &[".git", ".ccting"]);
    let out = init_command(top, &ting).env("CARGO", env!("CARGO")).env("CARGO_NET_OFFLINE", "true").output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("bad/Cargo.toml:1"), "{text}");
    assert!(!text.contains("tool fault:"), "{text}");
    assert!(!text.contains("listing-incomplete"), "{text}");
    assert_eq!(file_bytes(top, &[".git", ".ccting"]), before, "{text}");
}

#[cfg(unix)]
#[test]
fn init_stops_with_exit_1_when_cargo_refuses_an_unlisted_workspace_member() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "Cargo.toml", "[workspace]\nmembers = []\nresolver = \"2\"\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "crates/a/src/lib.rs", "pub fn one() -> i32 { 1 }\n");
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates/a\"]\n");
    write(top, ".gitignore", ".ccting/\ntarget/\n");
    commit_all(top);
    let indexed = ting.call("init", top);
    assert!(indexed.status.success(), "{indexed:?}");
    let before = file_bytes(top, &[".git", ".ccting"]);
    let out = init(top, &ting);
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("Cargo refuses to list a package its workspace does not list"), "{text}");
    assert!(text.contains("believes it's in a workspace"), "{text}");
    assert!(!text.contains("tool fault:"), "{text}");
    assert_eq!(file_bytes(top, &[".git", ".ccting"]), before, "{text}");
}

#[cfg(unix)]
#[test]
fn init_ends_as_a_named_fault_when_a_cargo_root_holds_no_package() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "Cargo.toml", "[workspace]\nmembers = []\nresolver = \"2\"\n");
    write(top, ".gitignore", ".ccting/\ntarget/\n");
    commit_all(top);
    let indexed = ting.call("init", top);
    assert!(indexed.status.success(), "{indexed:?}");
    let before = file_bytes(top, &[".git", ".ccting"]);
    let out = init(top, &ting);
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(4), "{text}");
    assert!(text.contains("tool fault: no-package;"), "{text}");
    assert!(!top.join("jin.toml").exists(), "{text}");
    assert!(!top.join(".code-chi/jin.toml").exists(), "{text}");
    assert_eq!(file_bytes(top, &[".git", ".ccting"]), before, "{text}");
}

#[test]
fn init_ends_as_no_runner_without_settings_or_detectable_runner() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "notes.txt", "notes\n");
    commit_all(top);
    let out = init(top, &ting);
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(4), "{text}");
    assert!(text.contains("tool fault: no-runner;"), "{text}");
    assert!(text.replace('\\', "/").contains(".code-chi/jin.toml"), "{text}");
    assert!(text.lines().any(|line| line == r#"levels = ["zut", "zit", "rit"]"#), "{text}");
    assert!(text.lines().any(|line| line == "[[runner]]"), "{text}");
    let remedy = String::from_utf8_lossy(&out.stderr)
        .lines()
        .find_map(|line| line.split_once("tool fault: no-runner; slower path: ").map(|(_, remedy)| remedy.replace('\\', "/")))
        .expect(&text);
    let mut rest = remedy.as_str();
    for token in ["write ", ".code-chi/jin.toml", "by hand", "level words", "[[runner]]", "cjin init again"] {
        rest = rest.split_once(token).unwrap_or_else(|| panic!("{token:?} is missing or out of order in the remedy: {remedy}")).1;
    }
    assert!(!top.join(".code-chi").exists(), "{text}");
    assert!(!top.join("jin.toml").exists(), "{text}");
}

#[test]
fn r70_init_asks_ting_in_batches_and_says_what_it_measures() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    let n = 24;
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\"]\nresolver = \"2\"\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    let modules: String = (0..n).map(|i| format!("pub mod m{i};\n")).collect();
    write(top, "crates/a/src/lib.rs", &modules);
    for i in 0..n {
        write(top, &format!("crates/a/src/m{i}.rs"), &format!("pub fn f{i}() -> u32 {{\n    {i}\n}}\n"));
        write(top, &format!("crates/a/tests/t{i}.rs"), &format!("#[test]\nfn t{i}() {{\n    assert_eq!(a::m{i}::f{i}(), {i});\n}}\n"));
    }
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates/a\"]\n\n\
        [[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n");
    std::fs::write(top.join(".gitignore"), ".ccting/\ntarget/\n").unwrap();
    commit_all(top);
    let log = tools.path().join("calls");
    let wrapper = crate::scratch_ting::write_program(&tools.path().join("ccting"), &format!(
        "#!/bin/sh\necho \"$1\" >> '{}'\nexec '{}' \"$@\"\n",
        log.to_str().unwrap().replace('\'', "'\\''"), ting.wrapper().to_str().unwrap().replace('\'', "'\\''")
    ), &format!(
        "@echo off\r\n>>\"{}\" echo %1\r\n\"{}\" %*\r\nexit /b %ERRORLEVEL%\r\n",
        crate::scratch_ting::batch_safe(log.to_str().unwrap()), crate::scratch_ting::batch_path(&ting.wrapper())
    ));
    let indexed = ting.call("init", top);
    let out = init_command(top, &ting).env("CJIN_CCTING", &wrapper).arg("--undeclared").output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).lines().count(), n, "{out:?}");
    let asked = std::fs::read_to_string(&log).unwrap_or_default().lines().filter(|l| *l == "affected").count();
    assert!(asked <= 14, "init asked Ting {asked} questions about {n} test files: not in batches");
    assert!(String::from_utf8_lossy(&out.stderr).contains(&format!("measuring {n} test files")), "{out:?}");
}

#[cfg(unix)]
#[test]
fn init_told_to_stop_during_pytest_listing_has_no_save_clause() {
    use std::time::{Duration, Instant};

    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::stand_in();
    ready_ting::ready_ting(&ting);
    write(top, "jin.toml", "levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['z']\n");
    write(top, "z/test_a.py", "# codechi:test zut\ndef test_a():\n    assert True\n");
    write(top, "z/conftest.py", "import pathlib, time\npathlib.Path(__file__).with_name('listing-started').touch()\ntime.sleep(200)\n");
    commit_all(top);
    let mut child = init_command(top, &ting).stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped()).spawn().unwrap();
    let started = Instant::now();
    while !top.join("z/listing-started").exists() {
        if child.try_wait().unwrap().is_some() || started.elapsed() > Duration::from_secs(120) {
            let _ = child.kill();
            panic!("pytest listing did not start: {:?}", child.wait_with_output().unwrap());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(Command::new("kill").args(["-TERM", &child.id().to_string()]).status().unwrap().success());
    let out = child.wait_with_output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(5), "{text}");
    let told: Vec<_> = text.lines().filter(|line| line.starts_with("Jin was told to stop; ")).collect();
    assert_eq!(told.len(), 1, "{text}");
    assert_eq!(text.lines().rfind(|line| !line.trim().is_empty()), Some(told[0]), "{text}");
    assert_eq!(told[0], "Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command.", "{text}");
    assert!(!text.contains("not kept") && !text.contains("tool fault:"), "{text}");
}

#[cfg(unix)]
#[test]
fn init_told_to_stop_after_one_root_listed_keeps_that_listing_and_exits_5() {
    use std::fs::{File, OpenOptions};
    use std::process::Stdio;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let pipes = tempfile::tempdir().unwrap();
    let started = pipes.path().join("started");
    let hold = pipes.path().join("hold");
    assert!(Command::new("mkfifo").args([&started, &hold]).status().unwrap().success());
    let ting = ScratchTing::stand_in();
    ready_ting::ready_ting(&ting);
    write(top, "jin.toml", "levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['a', 'b']\n");
    write(top, "a/test_a.py", "# codechi:test zut\ndef test_a():\n    assert True\n");
    write(top, "b/test_b.py", "# codechi:test zut\ndef test_b():\n    assert True\n");
    write(top, "b/conftest.py", &format!(
        "with open({:?}, 'w') as started:\n    started.write('listing b\\n')\nwith open({:?}, 'r') as hold:\n    hold.read()\n",
        started.to_str().unwrap(), hold.to_str().unwrap(),
    ));
    commit_all(top);

    let mut child = init_command(top, &ting).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let pid = child.id();
    let (send, ready) = mpsc::channel();
    let reader = started.clone();
    thread::spawn(move || {
        let _ = send.send(File::open(reader).and_then(std::io::read_to_string));
    });
    let timeout = Duration::from_secs(120);
    let output_text = |out: &Output| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if !matches!(ready.recv_timeout(timeout), Ok(Ok(line)) if line == "listing b\n") {
        let _ = child.kill();
        let out = child.wait_with_output().unwrap();
        let _ = OpenOptions::new().read(true).write(true).open(&started);
        panic!("pytest listing b did not start: {}", output_text(&out));
    }
    assert!(Command::new("kill").args(["-TERM", &pid.to_string()]).status().unwrap().success());
    let (send, ended) = mpsc::channel();
    thread::spawn(move || {
        let _ = send.send(child.wait_with_output());
    });
    let out = ended.recv_timeout(timeout).unwrap_or_else(|_| {
        let _ = Command::new("kill").args(["-KILL", &pid.to_string()]).status();
        panic!("cjin did not end after the stop");
    }).unwrap();
    let text = output_text(&out);
    assert_eq!(out.status.code(), Some(5), "{text}");
    let told: Vec<_> = text.lines().filter(|line| line.starts_with("Jin was told to stop; ")).collect();
    let expected = "Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command.";
    assert_eq!(told, [expected], "{text}");
    assert_eq!(text.lines().rfind(|line| !line.trim().is_empty()), Some(expected), "{text}");
    assert!(!text.lines().any(|line| line.starts_with("4:")), "{text}");
    assert!(!text.contains("tool fault:") && !text.contains("not kept"), "{text}");
    assert!(!text.contains("was not started, because Jin was told to stop"), "{text}");

    let id = cjin_repo_git::open_repo(top).unwrap().id.expect("fixture repository has a commit");
    let db = cjin_store_db::open_store(
        &ting.jin_state(), cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write,
    ).unwrap();
    let findings = cjin_store::History::findings(&db).unwrap();
    let sources: Vec<_> = findings.iter().filter(|(kind, _)| kind == "listing")
        .map(|(_, message)| message.split_once('\t').unwrap().0).collect();
    assert_eq!(sources, vec!["py:a"], "{text}");
}

#[cfg(unix)]
fn init_stopped_during_prune(top: &Path, ting: &ScratchTing, bin: &Path, marker: &Path) -> Output {
    use std::os::unix::fs::PermissionsExt;

    let git = Command::new("sh").args(["-c", "command -v git"]).output().unwrap();
    assert!(git.status.success(), "{git:?}");
    let git = std::fs::canonicalize(String::from_utf8(git.stdout).unwrap().trim()).unwrap();
    let script = bin.join("git");
    std::fs::write(&script, r#"#!/bin/sh
if [ -f "$CJIN_TEST_AFTER_PRUNE" ]; then
  printf '%s\n' "$*" >> "$CJIN_TEST_AFTER_PRUNE"
fi
worktree=0
list=0
for arg in "$@"; do
  case "$arg" in
    worktree) worktree=1 ;;
    list) list=1 ;;
  esac
done
if [ "$worktree" = 1 ] && [ "$list" = 1 ]; then
  : >> "$CJIN_TEST_AFTER_PRUNE"
  kill -TERM "$PPID"
  exec sleep 5
fi
exec "$CJIN_TEST_REAL_GIT" "$@"
"#).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var_os("PATH").unwrap();
    let path = std::env::join_paths(std::iter::once(bin.to_path_buf()).chain(std::env::split_paths(&path))).unwrap();
    init_command(top, ting).env("PATH", path).env("CJIN_TEST_REAL_GIT", git)
        .env("CJIN_TEST_AFTER_PRUNE", marker).output().unwrap()
}

#[cfg(unix)]
#[test]
fn init_told_to_stop_during_the_prune_after_a_listing_fault_exits_4_naming_it() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::stand_in();
    ready_ting::ready_ting(&ting);
    write(top, "jin.toml", "[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['a']\n\n\
        [[runner]]\nname = 'bad'\nkind = 'pytest'\nprogram = 'cjin-intentionally-missing-python'\nroots = ['b']\n");
    write(top, "a/test_a.py", "# codechi:test zut\ndef test_a():\n    assert True\n");
    write(top, "b/test_b.py", "# codechi:test zut\ndef test_b():\n    assert True\n");
    commit_all(top);
    let config = top.join("jin.toml");
    let before = std::fs::read(&config).unwrap();
    let bin = tempfile::tempdir().unwrap();
    let marker = bin.path().join("after-prune");
    let out = init_stopped_during_prune(top, &ting, bin.path(), &marker);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let text = format!("{}{stderr}", String::from_utf8_lossy(&out.stdout));
    assert!(marker.is_file(), "{text}");
    assert_eq!(out.status.code(), Some(4), "{text}");
    assert!(text.contains("the pytest runner's listing failed: bad:b: "), "{text}");
    assert!(stderr.lines().rfind(|line| !line.trim().is_empty())
        .is_some_and(|line| line.starts_with("cjin: tool fault: tool-missing;")), "{text}");
    assert_eq!(text.lines().filter(|line| line.starts_with("Jin was told to stop; ")).count(), 1, "{text}");
    assert!(!text.contains("git worktree list"), "{text}");
    assert_eq!(std::fs::read(config).unwrap(), before, "{text}");
}

#[cfg(unix)]
#[test]
fn init_told_to_stop_during_the_prune_exits_5_keeps_the_listing_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::stand_in();
    ready_ting::ready_ting(&ting);
    write(top, "jin.toml", "[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['a']\n");
    write(top, "a/test_a.py", "# codechi:test zut\ndef test_a():\n    assert True\n");
    commit_all(top);
    let config = top.join("jin.toml");
    let before = std::fs::read(&config).unwrap();
    let bin = tempfile::tempdir().unwrap();
    let marker = bin.path().join("after-prune");
    let out = init_stopped_during_prune(top, &ting, bin.path(), &marker);
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(5), "{text}");
    let told: Vec<_> = text.lines().filter(|line| line.starts_with("Jin was told to stop; ")).collect();
    assert_eq!(told.len(), 1, "{text}");
    assert_eq!(text.lines().rfind(|line| !line.trim().is_empty()), Some(told[0]), "{text}");
    assert!(!text.lines().any(|line| line.starts_with("4:")), "{text}");
    assert!(!text.contains("tool fault:") && !text.contains("not kept"), "{text}");
    assert!(!text.contains("was not started, because Jin was told to stop"), "{text}");
    assert!(!text.contains("was not written, because Jin was told to stop"), "{text}");
    assert_eq!(std::fs::read_to_string(marker).unwrap(), "", "{text}");
    assert!(!text.contains("git worktree list"), "{text}");
    assert_eq!(std::fs::read(config).unwrap(), before, "{text}");

    let id = cjin_repo_git::open_repo(top).unwrap().id.expect("fixture repository has a commit");
    let db = cjin_store_db::open_store(
        &ting.jin_state(), cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write,
    ).unwrap();
    let findings = cjin_store::History::findings(&db).unwrap();
    assert!(findings.iter().any(|(kind, message)| kind == "listing" && message.starts_with("py:a\t")), "{findings:?}");
}

#[cfg(unix)]
#[test]
fn init_told_to_stop_while_it_waits_for_ting_exits_5_with_the_told_line() {
    use std::time::{Duration, Instant};

    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::stand_in();
    let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n";
    write(top, "jin.toml", config);
    write(top, "z/test_a.py", "# codechi:test zut\n\n\ndef test_a():\n    assert True\n");
    commit_all(top);
    let asked = tools.path().join("asked");
    let silent = crate::scratch_ting::write_program(&tools.path().join("ccting"), &format!(
        "#!/bin/sh\n: > '{}'\nexec sleep 200\n", asked.to_str().unwrap().replace('\'', "'\\''")
    ), "");
    let mut child = init_command(top, &ting).env("CJIN_CCTING", &silent)
        .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    let started = Instant::now();
    while !asked.exists() {
        if child.try_wait().unwrap().is_some() || started.elapsed() > Duration::from_secs(120) {
            let _ = child.kill();
            panic!("init did not ask Ting: {:?}", child.wait_with_output().unwrap());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(Command::new("kill").args(["-TERM", &child.id().to_string()]).status().unwrap().success());
    let out = child.wait_with_output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(5), "{text}");
    let told: Vec<&str> = text.lines().filter(|line| line.starts_with("Jin was told to stop; ")).collect();
    assert_eq!(told.len(), 1, "{text}");
    assert_eq!(told[0], "Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command.", "{text}");
    assert_eq!(text.lines().rfind(|line| !line.trim().is_empty()), Some(told[0]), "{text}");
    assert!(!text.contains("tool fault:") && !text.contains("Ting is not ready"), "{text}");
    assert_eq!(std::fs::read_to_string(top.join("jin.toml")).unwrap(), config, "{text}");
}
