// codechi:test rit
//! The Swift runner on a real package: a library and one test target holding an XCTest class and a Swift Testing
//! function in two files.
use super::*;
use cjin_runner_swift::Swift;
use std::fs;

const ID: &str = "r:sample/Tests/CoreTests/PriceTests.swift::CoreTests.PriceTests/testCents";
const TESTING: &str = "r:sample/Tests/CoreTests/RoundTests.swift::CoreTests.rounds()";
const FILES: [(&str, &str); 4] = [
    ("sample/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Sample\",\n    \
        targets: [\n        .target(name: \"Core\"),\n        .testTarget(name: \"CoreTests\", dependencies: [\"Core\"]),\n    ]\n)\n"),
    ("sample/Sources/Core/Price.swift", "public func cents(_ dollars: Int) -> Int { dollars * 100 }\n"),
    ("sample/Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\nfinal class PriceTests: XCTestCase {\n    \
        func testCents() { XCTAssertEqual(cents(2), 200) }\n}\n"),
    ("sample/Tests/CoreTests/RoundTests.swift", "// codechi:test zut\nimport Testing\n@testable import Core\n\n@Test func rounds() { #expect(cents(1) == 100) }\n"),
];

#[test]
fn swift_lists_and_runs_xctest_and_swift_testing_by_exact_id() {
    let tracked: Vec<&str> = FILES.iter().map(|(f, _)| *f).collect();
    fixture("swift", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        for (file, text) in FILES {
            fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
            fs::write(top.join(file), text).unwrap();
        }
        let config = &ctx.config.runners[0];
        let runner = Swift::new(ctx);
        let platform = ctx.evaluator.now(cjin_rows::DECL, "platform");
        let result = check(&runner, config, ID, &[TESTING], &[], &platform);
        let (_, _, members) = result.group.clone().expect("the files the test target is built from");
        let source = ctx.evaluator.now(cjin_rows::WT, "sample/Sources/Core/Price.swift");
        assert!(members.contains(&source), "{members:?}");
        let testing = runner.run(&TestCase::parse(TESTING, config).unwrap()).unwrap();
        assert_passed(&testing);
        let listing = runner.list(config, "sample/Tests/CoreTests/RoundTests.swift").unwrap();
        assert_eq!(listing.tests, [TESTING], "a listing of one file names only its tests");
        fs::write(top.join(FILES[3].0), FILES[3].1.replace("== 100", "== 101")).unwrap();
        let rebuilt = Swift::new(ctx);
        let both = [TestCase::parse(ID, config).unwrap(), TestCase::parse(TESTING, config).unwrap()];
        let failing = rebuilt.run(&both[1]).unwrap();
        assert_eq!(failing.outcome, "fail", "{}", failing.output);
        let one = rebuilt.run_file(&[&both[0]]).unwrap();
        assert_passed(&one[0]);
        let tracer = tracer_fake::Fake::new([unseen(UNSEEN), unseen(LOST), unseen(START)]);
        let faulty = Swift::new(Execution { tracer: &tracer, ..ctx });
        check_refusal(&faulty, config, ID);
        check_fault(&faulty, config, ID, LOST);
        check_fault(&faulty, config, ID, START);
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls[0].cwd, top.join("sample"));
        assert_eq!(&calls[0].args[..5], ["test", "--skip-build", "--disable-sandbox", "--test-product", "CoreTests"]);
        assert_eq!(calls[0].args[5..7], ["--filter".to_string(), cjin_runner_swift::filter("CoreTests.PriceTests/testCents")]);
    });
}

#[test]
fn a_listed_test_is_found_in_the_file_that_declares_it() {
    let files = [
        ("T/A.swift".to_string(), "final class PriceTests: XCTestCase {\n func testCents() {}\n}\n".to_string()),
        ("T/B.swift".to_string(), "extension PriceTests { func testMore() {} }\n@Suite struct Rounding { @Test func up() {} }\n".to_string()),
        ("T/C.swift".to_string(), "@Test func free() {}\n".to_string()),
    ];
    let file = |id: &str| cjin_runner_swift::file_of("M", id, &files);
    assert_eq!(file("M.PriceTests/testCents").as_deref(), Some("T/A.swift"));
    assert_eq!(file("M.Rounding/up()").as_deref(), Some("T/B.swift"));
    assert_eq!(file("M.free()").as_deref(), Some("T/C.swift"));
    assert_eq!(file("M.missing()"), None);
    assert_eq!(cjin_runner_swift::filter("M.PriceTests/testCents"), "^M\\.PriceTests/testCents$");
    assert_eq!(cjin_runner_swift::filter("M.free()"), "^M\\.free\\(\\)");
}
