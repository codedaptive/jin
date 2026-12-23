// codechi:test validation
use super::fixture::Repo;

const PACKAGE: &str = r#"// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "Big",
    targets: [
        .target(name: "Kit"),
        .testTarget(name: "KitTests", dependencies: ["Kit"]),
    ]
)
"#;

const ADDED: usize = 100;

#[test]
fn sources_added_to_a_swift_target_folder_are_one_reason_with_their_count() {
    let repo = Repo::new("[[runner]]\nname = \"sw\"\nkind = \"swift\"\nroots = [\".\"]\n");
    repo.write(".gitignore", ".build/\n.swiftpm/\n");
    repo.write("Package.swift", PACKAGE);
    repo.write("Sources/Kit/Base.swift", "public func base() -> Int {\n    1\n}\n");
    repo.write("Tests/KitTests/KitTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Kit\n\n\
        final class KitTests: XCTestCase {\n    func testOne() { XCTAssertEqual(base(), 1) }\n    func testTwo() { XCTAssertEqual(base() + 1, 2) }\n}\n");
    repo.commit();
    repo.full(0);

    for n in 0..ADDED {
        repo.write(&format!("Sources/Kit/Added{n:03}.swift"), &format!("public func added{n:03}() -> Int {{\n    {n}\n}}\n"));
    }
    repo.git(&["add", "-A"]);
    let report = repo.json(&["prove"], 0);
    let rows = report["tests"].as_array().unwrap_or_else(|| panic!("{report}"));
    assert_eq!(rows.len(), 2, "{report}");
    for row in rows {
        assert_eq!(row["why"], serde_json::json!(["it is built from the files of Sources/Kit, and 100 changed files lie under it"]), "{row}");
    }
}
