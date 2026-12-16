// codechi:test zut
//! What the Swift runner reads, on plain text: a package description, XCTest's lines, Swift Testing's xUnit file; and
//! where Ting places a listed test.
use cjin_runner_swift::{owner_and_name, place, testing, xctest};
use cjin_ting::Declaration;

/// The k9 review: SwiftPM's description gives each target its real module (`My_CoreTests` for `My-CoreTests`) and
/// the files it is built from as SwiftPM resolves them: a new source git can see counts, one git ignores does not,
/// resources count, and so do `Package.swift` and the targets it depends on; `Package.resolved` never does.
#[test]
fn a_package_description_gives_each_target_its_module_and_what_it_is_built_from() {
    let described = r#"{"dependencies": [{"identity": "money", "path": "/elsewhere/Money", "type": "fileSystem"}],
        "products": [{"name": "Lib", "targets": ["My-Core"]}],
        "targets": [
        {"c99name": "My_CoreTests", "name": "My-CoreTests", "path": "Tests/My-CoreTests", "sources": ["t.swift"], "target_dependencies": ["My-Core"], "type": "test"},
        {"c99name": "My_Core", "name": "My-Core", "path": "Sources/My-Core", "sources": ["a.swift", "new.swift", "ignored.swift"],
         "resources": [{"path": "/top/pkg/Sources/My-Core/data.json", "rule": {"copy": {}}}], "product_dependencies": ["Money"], "type": "library"},
        {"c99name": "Gen", "name": "Gen", "path": "Plugins/Gen", "sources": ["p.swift"], "type": "plugin"}
    ]}"#;
    let package = cjin_runner_swift::Package::from_describe(std::path::Path::new("/top"), "pkg", described).unwrap();
    let modules: Vec<(&str, &str, bool)> = package.targets.iter().map(|t| (t.name.as_str(), t.module.as_str(), t.test)).collect();
    assert_eq!(modules, [("My-CoreTests", "My_CoreTests", true), ("My-Core", "My_Core", false)], "a plugin builds no test");
    assert_eq!(package.test_module("My_CoreTests").map(|t| t.name.as_str()), Some("My-CoreTests"));
    let visible = ["pkg/Package.swift", "pkg/Package.resolved", "pkg/Sources/My-Core/a.swift", "pkg/Sources/My-Core/new.swift",
        "pkg/Sources/My-Core/data.json", "pkg/Tests/My-CoreTests/t.swift", "README.md"].map(String::from).into();
    assert_eq!(package.sources("My-CoreTests", &visible), ["pkg/Package.swift", "pkg/Sources/My-Core/a.swift", "pkg/Sources/My-Core/data.json",
        "pkg/Sources/My-Core/new.swift", "pkg/Tests/My-CoreTests/t.swift"]);
    assert_eq!(package.products_of("My-CoreTests"), ["Money"]);
    assert_eq!(package.locals, [("money".to_string(), "/elsewhere/Money".to_string())]);
    assert_eq!(package.product("Lib"), Some(&vec!["My-Core".to_string()]));
    assert_eq!(package.test_target_of("pkg/Tests/My-CoreTests/t.swift").map(|t| t.module.as_str()), Some("My_CoreTests"));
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

/// k12 review, list two: an xUnit file cut short (the run was stopped while it was written) gives no end for the test
/// it cuts, never a pass; the tests before it keep theirs.
#[test]
fn a_swift_testing_xunit_file_cut_short_never_passes_the_test_it_cuts() {
    let xml = r#"<testsuites><testsuite name="TestResults">
        <testcase classname="ShopTests" name="first()" time="0.1"><failure message="only_first"/></testcase>
        <testcase classname="ShopTests" name="cut()" time="0.1"><fail"#;
    let ended = testing(xml);
    assert_eq!(ended["ShopTests.first()"].outcome, "fail");
    assert!(!ended.contains_key("ShopTests.cut()"), "a test cut short ended: {ended:?}");
}

/// k12 review, list two (ruling 73): Swift Testing's console lines say which tests recorded an issue or failed, by
/// the name printed, so a run stopped before its xUnit file was written keeps them; a display name and XCTest's lines
/// say nothing here.
#[test]
fn swift_testing_console_lines_say_which_tests_failed() {
    let output = "\u{100784}  Test bad() started.\n\
        \u{100884}  Test up(by:) recorded an issue at T.swift:4:37: Expectation failed: only_up\n\
        \u{100884}  Test bad() failed after 0.001 seconds with 1 issue.\n\
        \u{100884}  Test \"Nice name\" failed after 0.001 seconds with 1 issue.\n\
        Test Case '-[CoreTests.PriceTests testRound]' failed (0.010 seconds).\n\
        \u{100884}  Test run with 3 tests failed after 0.001 seconds with 2 issues.\n";
    let failed = cjin_runner_swift::testing_failed(output);
    assert_eq!(failed.keys().map(String::as_str).collect::<Vec<_>>(), ["bad()", "run with 3 tests", "up(by:)"], "{failed:?}");
    assert!(failed["up(by:)"].contains("only_up"), "{failed:?}");
}
