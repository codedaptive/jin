// codechi:test rit
//! Trial 4 (TRIAL-4.md): each refusal or wrong behaviour the tester met, done again on a small repository of the same
//! kind, with what rulings 86 to 90 say must happen instead.

use super::fixture::{checked, Repo};
use super::report::test;
use std::fs;
use std::time::{Duration, Instant};

/// Writes `text` to `file` as it is, with no declaration line added.
fn raw(repo: &Repo, file: &str, text: &str) {
    let path = repo.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A pytest repository whose one zone names `shop/cart.py` and each of `count` test files on its own path, as `init`
/// wrote dan's map, each test file declared zut and using `shop.cart`.
fn listed_one_by_one(count: usize) -> Repo {
    let mut paths = vec!["'shop'".to_string()];
    paths.extend((0..count).map(|n| format!("'tests/test_cart{n}.py'")));
    let repo = Repo::new(&format!(
        "[[runner]]\nname='py'\nkind='pytest'\nprogram='/opt/homebrew/bin/python3'\nroots=['tests']\n\n[[zone]]\nname='shop'\npaths=[{}]\n",
        paths.join(", ")
    ));
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "shop/__init__.py", "");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    for n in 0..count {
        raw(&repo, &format!("tests/test_cart{n}.py"), &format!("# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total{n}():\n    assert total([{n}, 1]) == {n} + 1\n"));
    }
    repo
}

/// Item 1 (ruling 86): a zone of 2,000 paths, planned with the default base right after committing (dan), and a change
/// that selects 2,000 test files; on k14 the first plan ended "database error: backend error: Expression tree is too
/// large (maximum depth 1000)", exit 4.
#[test]
fn item_1_a_zone_of_2000_paths_and_a_selection_of_2000_test_files_plan() {
    let repo = listed_one_by_one(2000);
    repo.commit();
    repo.git(&["branch", "upstream"]);
    repo.git(&["branch", "--set-upstream-to=upstream"]);
    repo.index();
    checked(repo.cjin(&["init"]).output().unwrap(), 0);
    let quiet = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0);
    assert!(!quiet.contains("database error"), "{quiet}");
    raw(&repo, "shop/cart.py", "def total(prices):\n    return sum(list(prices))\n");
    let plan = checked(repo.cjin(&["prove", "--level", "zut", "--plan"]).output().unwrap(), 0);
    let files: std::collections::BTreeSet<&str> = plan.lines().filter(|l| l.starts_with("would run"))
        .filter_map(|l| l.split_whitespace().find(|w| w.contains("tests/test_cart"))).map(|w| w.split("::").next().unwrap()).collect();
    assert_eq!(files.len(), 2000, "{}", plan.lines().take(20).collect::<Vec<_>>().join("\n"));
}

/// A Swift package: Core and its fast test target CoreTests, in zone `core`, committed.
fn slow_package() -> Repo {
    let repo = Repo::new("[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n\n[[zone]]\nname = \"core\"\npaths = [\"Sources/Core\", \"Tests\"]\n");
    repo.write(".gitignore", ".build/\n.swiftpm/\n");
    repo.write("Package.swift", &manifest(""));
    repo.write("Sources/Core/Price.swift", "public func cents(_ dollars: Int) -> Int {\n    dollars * 100\n}\n");
    repo.write("Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\n\
        final class PriceTests: XCTestCase {\n    func testCents() { XCTAssertEqual(cents(2), 200) }\n}\n");
    repo.commit();
    repo
}

/// The package's manifest, with `more` targets after CoreTests.
fn manifest(more: &str) -> String {
    format!("// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Slow\",\n    targets: [\n        \
        .target(name: \"Core\"),\n        .testTarget(name: \"CoreTests\", dependencies: [\"Core\"]),\n{more}    ]\n)\n")
}

/// SlowTests, a new test target whose three Swift Testing tests each sleep 100 s: past their own 30 s limit and past
/// their file's.
fn add_slow_tests(repo: &Repo) {
    repo.write("Package.swift", &manifest("        .testTarget(name: \"SlowTests\", dependencies: [\"Core\"]),\n"));
    repo.write("Tests/SlowTests/WaitTests.swift", "// codechi:test zut\nimport Foundation\nimport Testing\n@testable import Core\n\n\
        @Test func slowA() { Thread.sleep(forTimeInterval: 100); #expect(cents(1) == 100) }\n\n\
        @Test func slowB() { Thread.sleep(forTimeInterval: 100); #expect(cents(2) == 200) }\n\n\
        @Test func slowC() { Thread.sleep(forTimeInterval: 100); #expect(cents(3) == 300) }\n");
}

const SLOW_A: &str = "sw:Tests/SlowTests/WaitTests.swift::SlowTests.slowA()";
const SLOW_B: &str = "sw:Tests/SlowTests/WaitTests.swift::SlowTests.slowB()";

/// The processes still running whose command line names the fixture's folder (its repository, its state and the
/// SwiftPM build under it), each line as `ps` gives it.
fn left_running(repo: &Repo) -> Vec<String> {
    let home = repo.root.parent().unwrap().display().to_string();
    let out = std::process::Command::new("ps").args(["-A", "-o", "pid=,ppid=,command="]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.contains(&home) && !l.contains("ccting")).map(str::to_string).collect()
}

/// Ends what `left_running` found, so one failing case leaves nothing behind.
fn end_all(lines: &[String]) {
    for line in lines {
        if let Some(pid) = line.split_whitespace().next() {
            let _ = std::process::Command::new("kill").args(["-9", pid]).status();
        }
    }
}

/// One `prove --level zut --within <within>` with its JSON report, exit and how long it took.
fn bounded(repo: &Repo, within: &str) -> (serde_json::Value, i32, Duration) {
    let started = Instant::now();
    let out = repo.cjin(&["prove", "--level", "zut", "--within", within, "--json"]).output().unwrap();
    let took = started.elapsed();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let report = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}{}", String::from_utf8_lossy(&out.stderr)));
    (report, out.status.code().unwrap_or(-1), took)
}

/// Items 2 and 3 (rulings 87 and 88): new Swift tests slower than their 30 s limit, proved under `--within` as the
/// tester did on moot-core. Each call keeps to the bound but for the time it takes to end what runs, saves what
/// finished, and stores a test that cannot finish inside its own limit as its error, so the next call does not launch
/// it again; no call says nothing was launched when something was; and no process the stopped tests started is left
/// running. On k14 the file run of the three tests ran past the bound and was stopped at its own limit, nothing was
/// saved, the call said "Nothing was launched", and swiftpm-testing-helper was left running.
#[test]
fn items_2_and_3_slow_swift_tests_under_within_make_progress_and_leave_nothing_running() {
    let repo = slow_package();
    repo.full(0);
    add_slow_tests(&repo);
    let (one, exit, took) = bounded(&repo, "90s");
    let left = left_running(&repo);
    end_all(&left);
    assert!(left.is_empty(), "processes the stopped tests started outlived cjin: {left:?}");
    assert!(took < Duration::from_secs(105), "the call took {took:?} under a 90 s bound: {one}");
    assert!(!one["findings"].to_string().contains("Nothing was launched"), "{one}");
    assert_eq!(test(&one, SLOW_A)["outcome"], "error", "the test past its own limit was not stored as its error: {one}");
    assert!([1, 5].contains(&exit), "exit {exit}: {one}");
    let (two, _, took) = bounded(&repo, "90s");
    let left = left_running(&repo);
    end_all(&left);
    assert!(left.is_empty(), "processes the stopped tests started outlived cjin: {left:?}");
    assert!(took < Duration::from_secs(105), "the call took {took:?} under a 90 s bound: {two}");
    assert_eq!(test(&two, SLOW_A)["answered"], true, "the stored error was launched again: {two}");
    assert_eq!(test(&two, SLOW_B)["outcome"], "error", "{two}");
}

/// Item 5 (ruling 90): `init` on a package with its tests in their own folder, as on dan. On k14 the map named each
/// test file ("tests/unit/test_r1.py", ...) and the split example put `dan` and its tests in two zones.
#[test]
fn item_5_init_names_the_folder_of_the_tests_it_places_and_the_split_keeps_them_with_their_code() {
    let repo = Repo::new("[[runner]]\nname='py'\nkind='pytest'\nprogram='/opt/homebrew/bin/python3'\nroots=['tests']\n");
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    raw(&repo, "dan/__init__.py", "");
    raw(&repo, "dan/records.py", "def total(prices):\n    return sum(prices)\n");
    raw(&repo, "dan/names.py", "def name(x):\n    return str(x)\n");
    raw(&repo, "tests/__init__.py", "");
    raw(&repo, "tests/unit/__init__.py", "");
    for n in 0..3 {
        raw(&repo, &format!("tests/unit/test_r{n}.py"), &format!("from dan.records import total\n\n\ndef test_t{n}():\n    assert total([{n}]) == {n}\n"));
    }
    repo.commit();
    repo.index();
    let text = checked(repo.cjin(&["init"]).output().unwrap(), 0);
    let map = fs::read_to_string(repo.root.join("jin.toml")).unwrap();
    assert!(map.contains("paths = [\"dan\", \"tests\"]"), "{map}\n{text}");
    assert!(!map.contains("test_r0.py"), "{map}");
    let again = checked(repo.cjin(&["init"]).output().unwrap(), 0);
    assert!(!again.contains("splitting dan"), "the split example separates dan from its tests: {again}");
}

/// Item 4 (ruling 89): a test target holding only `PassageTests.swift`, shaped like moot-core's file whose tests Ting
/// cannot place, and declaring no level. `init --undeclared` gives the line for the file the target is built from; once
/// it is added by hand, `prove` runs its tests and never refuses the file as holding none. On k14 the target's folder
/// was left out "because Jin does not know how a comment is written", with no line.
#[test]
fn item_4_a_test_ting_cannot_place_can_be_declared_and_run() {
    let config = "[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n\n[[zone]]\nname = \"core\"\npaths = [\"Sources/Core\", \"Tests/CoreTests\"]\n\n\
        [[zone]]\nname = \"shop\"\npaths = [\"Sources/Shop\", \"Tests/ShopTests\", \"Tests/ViewTests\"]\n";
    let repo = super::swift::package(config);
    let manifest = fs::read_to_string(repo.root.join("Package.swift")).unwrap();
    raw(&repo, "Package.swift", &manifest.replace(
        "        .testTarget(name: \"StoreTests\"",
        "        .testTarget(name: \"ViewTests\", dependencies: [\"Shop\"]),\n        .testTarget(name: \"StoreTests\"",
    ));
    let passages = super::trial3::PASSAGES.trim_start_matches("// codechi:test zut\n");
    raw(&repo, "Tests/ViewTests/PassageTests.swift", passages);
    repo.commit();
    repo.index();
    let out = repo.cjin(&["init", "--undeclared"]).output().unwrap();
    let lines = String::from_utf8_lossy(&out.stdout).to_string();
    let said = checked(out, 0);
    assert!(lines.contains("Tests/ViewTests/PassageTests.swift\t// codechi:test zut"), "{said}");
    assert!(!said.contains("does not know how a comment is written"), "{said}");
    raw(&repo, "Tests/ViewTests/PassageTests.swift", &format!("// codechi:test zut\n{passages}"));
    repo.write("Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.map { cents($0) }.reduce(0, +)\n}\n");
    let run = checked(repo.cjin(&["prove", "--level", "zut", "--base", "HEAD"]).output().unwrap(), 0);
    assert!(!run.contains("the runner lists no test in it"), "{run}");
    for name in ["PassageTests/explicitFirst()", "PassageTests/sampleKept()"] {
        assert!(run.lines().any(|l| l.starts_with("ran pass") && l.contains(name)), "{name}: {run}");
    }
}
