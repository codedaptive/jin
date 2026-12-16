// codechi:test zut
//! What the Swift runner reads, on plain text: a package description, XCTest's lines, Swift Testing's xUnit file.
use cjin_runner_swift::{testing, xctest, Package};

#[test]
fn a_package_description_gives_each_target_its_folder_and_dependencies() {
    let dump = r#"{"targets": [
        {"name": "Core", "type": "regular", "dependencies": []},
        {"name": "Shop", "type": "regular", "path": "lib/shop", "dependencies": [{"byName": ["Core", null]}, {"product": ["Algo", "swift-algo", null, null]}]},
        {"name": "ShopTests", "type": "test", "dependencies": [{"target": ["Shop", null]}]},
        {"name": "Gen", "type": "plugin", "dependencies": []}
    ]}"#;
    let top = std::env::temp_dir();
    let package = Package::from_dump(&top, "pkg", dump).unwrap();
    let folders: Vec<(&str, &str, bool)> = package.targets.iter().map(|t| (t.name.as_str(), t.folder.as_str(), t.test)).collect();
    assert_eq!(folders, [("Core", "pkg/Sources/Core", false), ("Shop", "pkg/lib/shop", false), ("ShopTests", "pkg/Tests/ShopTests", true)]);
    assert_eq!(package.target("Shop").unwrap().deps, ["Core"], "a product of another package is no target of this one");
    let mut closure: Vec<&str> = package.closure("ShopTests").iter().map(|t| t.name.as_str()).collect();
    closure.sort();
    assert_eq!(closure, ["Core", "Shop", "ShopTests"]);
    let files = ["pkg/Package.swift", "pkg/Sources/Core/a.swift", "pkg/lib/shop/b.swift", "pkg/Tests/ShopTests/t.swift", "pkg/Tests/Other/o.swift", "README.md"]
        .map(String::from);
    assert_eq!(package.sources("ShopTests", &files), ["pkg/Package.swift", "pkg/Sources/Core/a.swift", "pkg/lib/shop/b.swift", "pkg/Tests/ShopTests/t.swift"]);
    assert_eq!(package.test_target_of("pkg/Tests/ShopTests/t.swift").map(|t| t.name.as_str()), Some("ShopTests"));
}

#[test]
fn xctest_lines_and_the_swift_testing_xunit_file_give_each_test_its_end() {
    let output = "Test Case '-[CoreTests.PriceTests testCents]' passed (0.002 seconds).\n\
        Test Case '-[CoreTests.PriceTests testRound]' failed (0.010 seconds).\n\
        Test Case 'PriceTests.testLinux' skipped (0.000 seconds).\n";
    let ended = xctest(output);
    assert_eq!(ended["CoreTests.PriceTests/testCents"], ("pass".to_string(), 0.002));
    assert_eq!(ended["CoreTests.PriceTests/testRound"].0, "fail");
    assert_eq!(ended["PriceTests/testLinux"].0, "skipped");
    let xml = r#"<testsuites><testsuite name="TestResults">
        <testcase classname="ShopTests" name="totalAddsCents()" time="0.25"/>
        <testcase classname="ShopTests.Rounding" name="up(by:)" time="0.1"><failure message="Expectation failed"/></testcase>
        <testcase classname="ShopTests" name="later()" time="0"><skipped/></testcase>
    </testsuite></testsuites>"#;
    let ended = testing(xml);
    assert_eq!(ended["ShopTests.totalAddsCents()"], ("pass".to_string(), 0.25));
    assert_eq!(ended["ShopTests.Rounding/up(by:)"].0, "fail");
    assert_eq!(ended["ShopTests.later()"].0, "skipped");
}
