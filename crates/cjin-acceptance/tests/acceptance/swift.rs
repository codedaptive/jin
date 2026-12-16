// codechi:test rit
//! The Swift runner on a package: library targets Core and Shop (Shop depends on Core), a test target each declared
//! zut in the zone of its library, and StoreTests, which uses both and is declared rit. XCTest and Swift Testing both.
use super::report::{counts, test};
use super::*;

const ZONES: &str = "[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n\n\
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

/// The package, committed, with `jin.toml` holding `config` after the level words.
pub(super) fn package(config: &str) -> Repo {
    let repo = Repo::new(config);
    repo.write(".gitignore", ".build/\n.swiftpm/\n");
    repo.write("Package.swift", PACKAGE);
    repo.write("Sources/Core/Price.swift", "public func cents(_ dollars: Int) -> Int {\n    dollars * 100\n}\n");
    repo.write("Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.map(cents).reduce(0, +)\n}\n");
    repo.write("Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\n\
        final class PriceTests: XCTestCase {\n    func testCents() { XCTAssertEqual(cents(2), 200) }\n}\n");
    repo.write("Tests/ShopTests/CartTests.swift", "// codechi:test zut\nimport Testing\n@testable import Shop\n\n\
        @Test func totalAddsCents() { #expect(total([1, 2]) == 300) }\n");
    repo.write("Tests/StoreTests/CheckoutTests.swift", "// codechi:test rit\nimport XCTest\nimport Core\nimport Shop\n\n\
        final class CheckoutTests: XCTestCase {\n    func testCheckout() { XCTAssertEqual(total([3]), cents(3)) }\n}\n");
    repo.commit();
    repo
}

#[test]
fn a_one_line_edit_runs_only_what_it_reaches_and_a_repeat_runs_nothing() {
    let repo = package(ZONES);
    let first = repo.full(0);
    counts(&first, 2);
    assert_eq!(test(&first, PRICE)["outcome"], "pass", "{first}");
    assert_eq!(test(&first, CART)["outcome"], "pass", "{first}");
    assert!(!bundle(&repo.root.join(".build"), "StoreTests.xctest"), "a zut proof built the rit test target (ruling 42)");
    repo.write("Sources/Shop/Cart.swift", "import Core\n\npublic func total(_ items: [Int]) -> Int {\n    items.map { cents($0) }.reduce(0, +)\n}\n");
    let edited = repo.prove(&[CART]);
    assert!(edited["tests"].as_array().unwrap().iter().all(|t| t["test"] != PRICE), "{edited}");
    let again = repo.json(&["prove"], 0);
    counts(&again, 0);
    let above = repo.json(&["prove", "--level", "rit"], 0);
    assert_eq!(test(&above, CHECKOUT)["outcome"], "pass", "{above}");
    assert!(above["tests"].as_array().unwrap().iter().all(|t| t["test"] != PRICE || t["answered"] == true), "{above}");
}

#[test]
fn a_declared_swift_file_with_no_test_is_refused() {
    let repo = package(ZONES);
    repo.full(0);
    repo.write("Tests/CoreTests/EmptyTests.swift", "// codechi:test zut\nimport XCTest\n");
    repo.git(&["add", "-A"]);
    let report = repo.json(&["prove"], 3);
    let refusal = report["refusal"].as_str().unwrap_or_default();
    assert!(refusal.contains("Tests/CoreTests/EmptyTests.swift declares level zut, but the runner lists no test in it"), "{report}");
}

#[test]
fn an_undeclared_swift_test_file_the_change_touches_is_refused_with_its_line() {
    let repo = package(ZONES);
    repo.full(0);
    repo.write("Tests/CoreTests/RoundTests.swift", "import Testing\n@testable import Core\n\n@Test func rounds() { #expect(cents(1) == 100) }\n");
    repo.git(&["add", "-A"]);
    let report = repo.json(&["prove"], 3);
    let refusal = report["refusal"].as_str().unwrap_or_default();
    assert!(refusal.contains("Tests/CoreTests/RoundTests.swift declares no level. Add this line at its top: // codechi:test <level>"), "{report}");
    assert_eq!(report["ran"], 0, "{report}");
}

/// Whether a folder named `name` lies anywhere under `dir`.
fn bundle(dir: &std::path::Path, name: &str) -> bool {
    std::fs::read_dir(dir).into_iter().flatten().flatten().any(|entry| {
        let path = entry.path();
        entry.file_name() == name || path.is_dir() && !path.is_symlink() && bundle(&path, name)
    })
}
