// codechi:test zut
//! What the Swift runner reads, on plain text: a package description, XCTest's lines, Swift Testing's xUnit file; and
//! where Ting places a listed test.
use cjin_runner_swift::{owner_and_name, place, testing, xctest, Package};
use cjin_ting::Declaration;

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
    assert_eq!(package.products_of("ShopTests"), [("Algo".to_string(), Some("swift-algo".to_string()))]);
    let mut closure: Vec<&str> = package.closure("ShopTests").iter().map(|t| t.name.as_str()).collect();
    closure.sort();
    assert_eq!(closure, ["Core", "Shop", "ShopTests"]);
    let files = ["pkg/Package.swift", "pkg/Package.resolved", "pkg/Sources/Core/a.swift", "pkg/lib/shop/b.swift", "pkg/Tests/ShopTests/t.swift",
        "pkg/Tests/Other/o.swift", "README.md"].map(String::from);
    assert_eq!(package.sources("ShopTests", &files), ["pkg/Package.swift", "pkg/Sources/Core/a.swift", "pkg/lib/shop/b.swift", "pkg/Tests/ShopTests/t.swift"],
        "Package.resolved pins outside packages and is not built from");
    assert_eq!(package.test_target_of("pkg/Tests/ShopTests/t.swift").map(|t| t.name.as_str()), Some("ShopTests"));
}

#[test]
fn what_a_target_is_built_from_keeps_to_its_exclusions_sources_and_local_products() {
    let dump = r#"{"dependencies": [{"fileSystem": [{"identity": "money", "path": "/repo/Money"}]}],
        "products": [{"name": "Shop", "targets": ["Shop"]}],
        "targets": [
        {"name": "Shop", "type": "regular", "exclude": ["notes.md", "old"], "dependencies": [{"product": ["Money", "Money", null, null]}]},
        {"name": "Gen", "type": "regular", "sources": ["main.swift"], "resources": [{"path": "data.json", "rule": {"copy": {}}}], "dependencies": []},
        {"name": "ShopTests", "type": "test", "dependencies": [{"byName": ["Shop", null]}, {"byName": ["Gen", null]}, {"byName": ["Ledger", null]}]}
    ]}"#;
    let package = Package::from_dump(&std::env::temp_dir(), "", dump).unwrap();
    let files = ["Package.swift", "Sources/Shop/Cart.swift", "Sources/Shop/notes.md", "Sources/Shop/old/Legacy.swift",
        "Sources/Gen/main.swift", "Sources/Gen/data.json", "Sources/Gen/unused.swift", "Tests/ShopTests/T.swift"].map(String::from);
    assert_eq!(package.sources("ShopTests", &files), ["Package.swift", "Sources/Shop/Cart.swift", "Sources/Gen/main.swift",
        "Sources/Gen/data.json", "Tests/ShopTests/T.swift"]);
    assert_eq!(package.products_of("ShopTests"), [("Ledger".to_string(), None), ("Money".to_string(), Some("Money".to_string()))],
        "a name that is no target of this package is a product of another");
    assert_eq!(package.locals_named(Some("Money")), ["/repo/Money"]);
    assert_eq!(package.locals_named(None), ["/repo/Money"]);
    assert_eq!(package.product("Shop"), Some(&vec!["Shop".to_string()]));
}

#[test]
fn xctest_lines_give_each_test_its_end_and_only_its_own_diagnostics() {
    let output = "Test Case '-[CoreTests.PriceTests testCents]' started.\n\
        Test Case '-[CoreTests.PriceTests testCents]' passed (0.002 seconds).\n\
        Test Case '-[CoreTests.PriceTests testRound]' started.\n\
        /p/PriceTests.swift:9: error: -[CoreTests.PriceTests testRound] : XCTAssertEqual failed: only_round\n\
        Test Case '-[CoreTests.PriceTests testRound]' failed (0.010 seconds).\n";
    let ended = xctest(output, "CoreTests");
    assert_eq!((ended["CoreTests.PriceTests/testCents"].outcome.as_str(), ended["CoreTests.PriceTests/testCents"].seconds), ("pass", 0.002));
    assert_eq!(ended["CoreTests.PriceTests/testRound"].outcome, "fail");
    assert!(ended["CoreTests.PriceTests/testRound"].output.contains("only_round"));
    assert!(!ended["CoreTests.PriceTests/testCents"].output.contains("only_round"), "a failure leaked into another test's output");
    let linux = "Test Case 'PriceTests.testLinux' started at 2026-12-15 10:00:00.000\n\
        Test Case 'PriceTests.testLinux' skipped (0.000 seconds)\n\
        Test Case 'CoreTests.PriceTests.testFull' passed (0.001 seconds)\n";
    let ended = xctest(linux, "CoreTests");
    assert_eq!(ended["CoreTests.PriceTests/testLinux"].outcome, "skipped", "a Linux id without its module is the listed id: {ended:?}");
    assert_eq!(ended["CoreTests.PriceTests/testFull"].outcome, "pass", "{ended:?}");
}

#[test]
fn the_swift_testing_xunit_file_gives_each_test_its_end_and_a_parameterised_test_stays_one() {
    let xml = r#"<testsuites><testsuite name="TestResults">
        <testcase classname="ShopTests" name="totalAddsCents()" time="0.25"/>
        <testcase classname="ShopTests.Rounding" name="up(by:)" time="0.1"><failure message="Expectation failed: only_up"/></testcase>
        <testcase classname="ShopTests" name="later()" time="0"><skipped/></testcase>
        <testcase classname="ShopTests" name="scales(n:)" time="0.5"/>
        <testcase classname="ShopTests" name="scales(n:)" time="0.25"><failure message="n → 2"/></testcase>
        <testcase classname="ShopTests" name="scales(n:)" time="0.25"/>
    </testsuite></testsuites>"#;
    let ended = testing(xml);
    assert_eq!((ended["ShopTests.totalAddsCents()"].outcome.as_str(), ended["ShopTests.totalAddsCents()"].seconds), ("pass", 0.25));
    assert_eq!(ended["ShopTests.Rounding/up(by:)"].outcome, "fail");
    assert_eq!(ended["ShopTests.Rounding/up(by:)"].output, "Expectation failed: only_up");
    assert_eq!(ended["ShopTests.later()"].outcome, "skipped");
    let scales = &ended["ShopTests.scales(n:)"];
    assert_eq!((scales.outcome.as_str(), scales.seconds, scales.output.as_str()), ("fail", 1.0, "n → 2"),
        "one argument's failure was lost to a later passing row");
}

#[test]
fn ting_places_a_listed_test_in_the_one_file_of_its_target_that_declares_it() {
    let at = |path: &str, qualified: &str| Declaration { path: path.into(), qualified: qualified.into() };
    let ting = ting_fake::Fake {
        declarations: [
            ("testMore".to_string(), vec![at("T/Core/PriceMore.swift", "PriceTests::testMore"), at("T/Other/X.swift", "PriceTests::testMore")]),
            ("scales".to_string(), vec![at("T/Core/Round.swift", "scales"), at("T/Core/Round.swift", "scales")]),
            ("up".to_string(), vec![at("T/Core/A.swift", "Rounding::up"), at("T/Core/B.swift", "Other::up")]),
            ("twice".to_string(), vec![at("T/Core/A.swift", "twice"), at("T/Core/B.swift", "twice")]),
        ].into(),
        ..Default::default()
    };
    assert_eq!(owner_and_name("Core", "Core.Outer/Rounding/up(by:)"), Some((Some("Rounding".into()), "up".into())));
    assert_eq!(place(&ting, "Core", "Core.PriceTests/testMore", "T/Core").as_deref(), Ok("T/Core/PriceMore.swift"),
        "a method declared in an extension is placed in the extension's file");
    assert_eq!(place(&ting, "Core", "Core.scales(n:)", "T/Core").as_deref(), Ok("T/Core/Round.swift"));
    assert_eq!(place(&ting, "Core", "Core.Rounding/up()", "T/Core").as_deref(), Ok("T/Core/A.swift"));
    let none = place(&ting, "Core", "Core.missing()", "T/Core").unwrap_err();
    assert!(none.starts_with("Core.missing(): Ting places no declaration of it in T/Core") && none.contains("incomplete"), "{none}");
    let two = place(&ting, "Core", "Core.twice()", "T/Core").unwrap_err();
    assert!(two.contains("Ting places it in 2 files"), "{two}");
}
