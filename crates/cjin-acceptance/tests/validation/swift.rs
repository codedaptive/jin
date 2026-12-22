// codechi:test validation
//! The Swift runner on a package: library targets Core and Shop (Shop depends on Core), a test target each declared
//! zut in the zone of its library, and StoreTests, which uses both and is declared rit. XCTest and Swift Testing both;
//! one XCTest test declared in an extension of its class, in a file of its own; one parameterised Swift Testing test.
//! SwiftPM runs untraced (ruling 59) and builds every test target of the package (ruling 60), under Jin's state folder.
use super::report::{counts, test};
use super::*;

pub(super) const ZONES: &str = "[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n\n\
    [[zone]]\nname = \"core\"\npaths = [\"Sources/Core\", \"Tests/CoreTests\"]\n\n\
    [[zone]]\nname = \"shop\"\npaths = [\"Sources/Shop\", \"Tests/ShopTests\"]\n";

const PACKAGE: &str = r#"// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "Store",
    targets: [
        .target(name: "Core"),
        .target(name: "Shop", dependencies: ["Core"]),
        .testTarget(name: "CoreTests", dependencies: ["Core"]),
        .testTarget(name: "ShopTests", dependencies: ["Shop"]),
        .testTarget(name: "StoreTests", dependencies: ["Core", "Shop"]),
    ]
)
"#;

pub(super) const PRICE: &str = "sw:Tests/CoreTests/PriceTests.swift::CoreTests.PriceTests/testCents";
pub(super) const CART: &str = "sw:Tests/ShopTests/CartTests.swift::ShopTests.totalAddsCents()";
pub(super) const CHECKOUT: &str = "sw:Tests/StoreTests/CheckoutTests.swift::StoreTests.CheckoutTests/testCheckout";
pub(super) const MORE: &str = "sw:Tests/CoreTests/PriceMore.swift::CoreTests.PriceTests/testMore";
pub(super) const SCALES: &str = "sw:Tests/ShopTests/CartTests.swift::ShopTests.scales(n:)";

/// Said once per run when a Swift test ran (ruling 59), and once per package build (ruling 60).
const UNTRACED: &str = "the Swift tests ran untraced";
const COST: &str = "built all 3 of them (ruling 60)";

/// The test file of Shop with its parameterised test checking `check` for each argument.
fn cart_tests(check: &str) -> String {
    format!("// codechi:test zut\nimport Testing\n@testable import Shop\n\n@Test func totalAddsCents() {{ #expect(total([1, 2]) == 300) }}\n\n\
        @Test(arguments: [1, 2]) func scales(n: Int) {{ #expect({check}) }}\n")
}

/// The package, committed, with `jin.toml` holding `config` after the level words.
pub(super) fn package(config: &str) -> Repo {
    let repo = Repo::new(config);
    repo.write(".gitignore", ".build/\n.swiftpm/\n");
    repo.write("Package.swift", PACKAGE);
    repo.write("Sources/Core/Price.swift", "public func cents(_ dollars: Int) -> Int {\n    dollars * 100\n}\n");
    repo.write("Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.map(cents).reduce(0, +)\n}\n");
    repo.write("Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\n\
        final class PriceTests: XCTestCase {\n    func testCents() { XCTAssertEqual(cents(2), 200) }\n}\n");
    repo.write("Tests/CoreTests/PriceMore.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\n\
        extension PriceTests {\n    func testMore() { XCTAssertEqual(cents(3), 300) }\n}\n");
    repo.write("Tests/ShopTests/CartTests.swift", &cart_tests("total([n]) == n * 100"));
    repo.write("Tests/StoreTests/CheckoutTests.swift", "// codechi:test rit\nimport XCTest\nimport Core\nimport Shop\n\n\
        final class CheckoutTests: XCTestCase {\n    func testCheckout() { XCTAssertEqual(total([3]), cents(3)) }\n}\n");
    repo.commit();
    repo
}

#[test]
fn a_one_line_edit_runs_only_what_it_reaches_and_a_repeat_runs_nothing() {
    let repo = package(ZONES);
    let first = repo.full(0);
    counts(&first, 4);
    for id in [PRICE, MORE, CART, SCALES] {
        assert_eq!(test(&first, id)["outcome"], "pass", "{id}: {first}");
    }
    said_once(&first);
    assert!(!repo.root.join(".build").exists(), "SwiftPM built into the checkout");
    repo.write("Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.map { cents($0) }.reduce(0, +)\n}\n");
    let edited = repo.prove(&[CART, SCALES]);
    said_once(&edited);
    let again = repo.json(&["prove"], 0);
    counts(&again, 0);
    let above = repo.json(&["prove", "--level", "rit"], 0);
    assert_eq!(test(&above, CHECKOUT)["outcome"], "pass", "{above}");
    assert!(above["tests"].as_array().unwrap().iter().all(|t| t["test"] != PRICE || t["answered"] == true), "{above}");
}

#[test]
fn a_parameterised_test_fails_when_one_of_its_arguments_fails() {
    let repo = package(ZONES);
    repo.full(0);
    repo.write("Tests/ShopTests/CartTests.swift", &cart_tests("total([n]) == (n == 2 ? 0 : n * 100)"));
    let report = repo.json(&["prove"], 1);
    assert_eq!(test(&report, SCALES)["outcome"], "fail", "{report}");
    assert_eq!(test(&report, CART)["outcome"], "pass", "{report}");
}

/// The findings of `report` say once that the Swift tests ran untraced, and once what the build cost.
fn said_once(report: &serde_json::Value) {
    let findings: Vec<&str> = report["findings"].as_array().unwrap().iter().filter_map(|f| f.as_str()).collect();
    assert_eq!(findings.iter().filter(|f| f.contains(UNTRACED)).count(), 1, "{findings:?}");
    assert_eq!(findings.iter().filter(|f| f.contains(COST)).count(), 1, "{findings:?}");
}

#[test]
fn a_declared_swift_file_with_no_test_is_named_in_a_finding() {
    let repo = package(ZONES);
    repo.full(0);
    repo.write("Tests/CoreTests/EmptyTests.swift", "// codechi:test zut\nimport XCTest\n");
    repo.git(&["add", "-A"]);
    let report = repo.json(&["prove"], 0);
    assert!(report["refusal"].is_null(), "{report}");
    assert!(report["findings"].as_array().unwrap().iter().filter_map(|f| f.as_str()).any(|f|
        f.contains("Tests/CoreTests/EmptyTests.swift declares level zut, but the runner lists no test in it")), "{report}");
}

#[test]
fn an_undeclared_swift_test_file_the_change_touches_is_named_and_runs() {
    let repo = package(ZONES);
    repo.full(0);
    repo.write("Tests/CoreTests/RoundTests.swift", "import Testing\n@testable import Core\n\n@Test func rounds() { #expect(cents(1) == 100) }\n");
    repo.git(&["add", "-A"]);
    let report = repo.json(&["prove"], 0);
    assert!(report["findings"].as_array().unwrap().iter().filter_map(|f| f.as_str()).any(|f|
        f.contains("Tests/CoreTests/RoundTests.swift declares no level. Add this line on its first lines, before any code (an attribute such as #![cfg(unix)] is code): // codechi:test <level>")), "{report}");
    assert_ne!(report["ran"].as_u64().unwrap(), 0, "{report}");
    assert!(report["tests"].as_array().unwrap().iter().any(|t| t["test"].as_str().unwrap().contains("rounds")), "{report}");
}
