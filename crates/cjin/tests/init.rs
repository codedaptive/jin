// codechi:test rit
//! `cjin init` (ruling 46) on a scratch cargo workspace indexed by Ting: package `a` depends on `b`, and a's zut test
//! uses b's code.
use std::path::Path;
use std::process::{Command, Output};

fn write(top: &Path, file: &str, text: &str) {
    let path = top.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn ting() -> String {
    std::env::var("CJIN_CCTING").unwrap_or_else(|_| "ccting".into())
}

/// Whether Ting's server runs in this home: ccting starts one when none runs, and it outlives the command.
fn serving() -> bool {
    let out = Command::new(ting()).arg("daemon").output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim_start().starts_with("pid ")
}

/// `cjin init` in `top`, with the toolchain that built these tests: under `cjin` a test runs with a scratch home, where
/// rustup's proxies find no toolchain for `cargo metadata`.
fn init(top: &Path) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
    for (var, value) in [("RUSTUP_HOME", option_env!("RUSTUP_HOME")), ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"))] {
        if let Some(value) = value {
            command.env(var, value);
        }
    }
    command.current_dir(top).env_remove("CJIN_CONFIG").env("CARGO_TARGET_DIR", top.join("target")).arg("init").output().unwrap()
}

#[test]
fn r46_init_drafts_one_zone_per_package_and_says_which_to_merge_the_same_every_run() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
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
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let first = init(top);
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    let second = init(top);
    let third = init(top);
    let lines = undeclared(top);
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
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
    let state = tempfile::tempdir().unwrap();
    let top = dir.path();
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
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let run = || Command::new(env!("CARGO_BIN_EXE_cjin")).current_dir(top).env_remove("CJIN_CONFIG")
        .env("CJIN_STATE_DIR", state.path()).arg("init").output().unwrap();
    let loose = run();
    write(top, "jin.toml", &config("\"src/hooks\", \"tests/test_shell.py\""));
    let placed = run();
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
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
    write(top, "src/shop/__init__.py", "");
    write(top, "src/shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    write(top, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    write(top, "conftest.py", "import sys, os\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'src'))\n");
    let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n";
    write(top, "jin.toml", config);
    std::fs::write(top.join(".gitignore"), ".ccting/\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let out = init(top);
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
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
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
}

#[test]
fn init_drafts_a_zone_per_swift_library_target_places_each_test_target_and_lists_undeclared_files() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    swift_package(top);
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let out = init(top);
    let lines = undeclared(top);
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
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

/// `cjin init --undeclared` in `top`: its standard output, after checking it exits 0.
fn undeclared(top: &Path) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
    for (var, value) in [("RUSTUP_HOME", option_env!("RUSTUP_HOME")), ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"))] {
        if let Some(value) = value {
            command.env(var, value);
        }
    }
    let out = command.current_dir(top).env_remove("CJIN_CONFIG").env("CARGO_TARGET_DIR", top.join("target")).args(["init", "--undeclared"])
        .output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Zone `shop` already declared; beside it `tests/`: a declared test, an undeclared one, and a `test_helpers.py`
/// holding no test. init lists test files from what pytest lists (the helpers file is none), and leaves the zone as
/// it is, saying what to add.
#[test]
fn init_takes_test_files_from_the_runners_listing_and_never_changes_a_zone_that_exists() {
    let dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let top = dir.path();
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
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let run = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_cjin")).current_dir(top).env_remove("CJIN_CONFIG")
        .env("CJIN_STATE_DIR", state.path()).arg("init").args(args).output().unwrap();
    let out = run(&[]);
    let lines = run(&["--undeclared"]);
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
    assert!(indexed.status.success(), "{indexed:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert_eq!(std::fs::read_to_string(top.join("jin.toml")).unwrap(), config, "init changed a zone that existed: {text}");
    assert!(text.contains("\n    shop\ttests\n"), "ruling 90: {text}");
    assert_eq!(String::from_utf8_lossy(&lines.stdout), "tests/test_more.py\t# codechi:test rit\n",
        "a file holding no test was listed, or a test was missed: {}", String::from_utf8_lossy(&lines.stderr));
}

fn commit_all(top: &Path) {
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
}

/// Ruling 71: with no `jin.toml`, `cjin init` writes one with the levels line and the runner table it detects (a Cargo
/// workspace at the top); a `jin.toml` that exists keeps its runner tables as they are.
#[test]
fn r71_init_writes_the_runner_tables_it_detects_and_never_changes_existing_ones() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\"]\nresolver = \"2\"\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "crates/a/src/lib.rs", "pub fn one() -> u32 {\n    1\n}\n");
    write(top, "crates/a/tests/t.rs", "// codechi:test zut\n#[test]\nfn one() {\n    assert_eq!(a::one(), 1);\n}\n");
    std::fs::write(top.join(".gitignore"), ".ccting/\ntarget/\n").unwrap();
    commit_all(top);
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let first = init(top);
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap_or_default();
    let mine = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"mine\"\nkind = \"cargo\"\nroots = [\"crates/a\"]\n";
    write(top, "jin.toml", mine);
    let second = init(top);
    let kept = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
    assert!(indexed.status.success(), "{indexed:?}");
    let text = |out: &Output| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(first.status.code(), Some(0), "{}", text(&first));
    assert!(written.starts_with("levels = [\"zut\", \"zit\", \"rit\"]\n"), "{written}");
    assert!(written.contains("[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]"), "no cargo runner table: {written}");
    assert_eq!(second.status.code(), Some(0), "{}", text(&second));
    assert!(kept.starts_with(mine), "init changed the runner tables that existed: {kept}");
    assert!(!kept.contains("name = \"rs\""), "{kept}");
}

/// Ruling 70: `cjin init --undeclared` asks Ting in batches, a number of questions that grows with the logarithm of a
/// zone's size and never one per test file, and says first how many test files it will measure.
#[test]
fn r70_init_asks_ting_in_batches_and_says_what_it_measures() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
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
    let wrapper = tools.path().join("ccting");
    std::fs::write(&wrapper, format!("#!/bin/sh\necho \"$1\" >> {}\nexec {} \"$@\"\n", log.display(), ting())).unwrap();
    std::fs::set_permissions(&wrapper, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
    for (var, value) in [("RUSTUP_HOME", option_env!("RUSTUP_HOME")), ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"))] {
        if let Some(value) = value {
            command.env(var, value);
        }
    }
    let out = command.current_dir(top).env_remove("CJIN_CONFIG").env("CARGO_TARGET_DIR", top.join("target")).env("CJIN_CCTING", &wrapper)
        .args(["init", "--undeclared"]).output().unwrap();
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
    assert!(indexed.status.success(), "{indexed:?}");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).lines().count(), n, "{out:?}");
    let asked = std::fs::read_to_string(&log).unwrap_or_default().lines().filter(|l| *l == "affected").count();
    assert!(asked <= 14, "init asked Ting {asked} questions about {n} test files: not in batches");
    assert!(String::from_utf8_lossy(&out.stderr).contains(&format!("measuring {n} test files")), "{out:?}");
}
