// codechi:test rit
//! The Swift runner on a real package, untraced (ruling 59): a library and one test target holding an XCTest class
//! (one of its tests declared in an extension, in a file of its own), a Swift Testing function and a parameterised
//! one; Ting places each listed test (ruling 58).
use super::*;
use cjin_runner_swift::Swift;
use cjin_runner::ListingError;
use cjin_ting::Declaration;
use std::fs;

const ID: &str = "r:sample/Tests/CoreTests/PriceTests.swift::CoreTests.PriceTests/testCents";
const BAD: &str = "r:sample/Tests/CoreTests/PriceTests.swift::CoreTests.PriceTests/testBad";
const MORE: &str = "r:sample/Tests/CoreTests/PriceMore.swift::CoreTests.PriceTests/testMore";
const TESTING: &str = "r:sample/Tests/CoreTests/RoundTests.swift::CoreTests.rounds()";
const SCALES: &str = "r:sample/Tests/CoreTests/RoundTests.swift::CoreTests.scales(n:)";
const FILES: [(&str, &str); 6] = [
    ("sample/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"Sample\",\n    \
        targets: [\n        .target(name: \"Core\"),\n        .testTarget(name: \"CoreTests\", dependencies: [\"Core\"], resources: [.copy(\"input\")]),\n    ]\n)\n"),
    ("sample/Sources/Core/Price.swift", "public func cents(_ dollars: Int) -> Int { dollars * 100 }\n"),
    ("sample/Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\nfinal class PriceTests: XCTestCase {\n    \
        func testCents() { XCTAssertEqual(cents(2), 200) }\n    func testBad() { XCTFail(\"only_bad\") }\n}\n"),
    ("sample/Tests/CoreTests/PriceMore.swift", "// codechi:test zut\nimport XCTest\n@testable import Core\n\nextension PriceTests {\n    \
        func testMore() { XCTAssertEqual(cents(3), 300) }\n}\n"),
    ("sample/Tests/CoreTests/RoundTests.swift", "// codechi:test zut\nimport Testing\n@testable import Core\n\n@Test func rounds() { #expect(cents(1) == 100) }\n\n\
        @Test(arguments: [1, 2]) func scales(n: Int) { #expect(cents(n) == n * 100) }\n"),
    ("sample/Tests/CoreTests/input", "ok\n"),
];

/// Where Ting says each test is declared, as `ccting query` answers for this package.
fn ting() -> ting_fake::Fake {
    let at = |path: &str, qualified: &str| vec![Declaration { path: format!("sample/Tests/CoreTests/{path}"), qualified: qualified.into() }];
    ting_fake::Fake {
        declarations: [
            ("testCents".to_string(), at("PriceTests.swift", "PriceTests::testCents")),
            ("testBad".to_string(), at("PriceTests.swift", "PriceTests::testBad")),
            ("testMore".to_string(), at("PriceMore.swift", "PriceTests::testMore")),
            ("rounds".to_string(), at("RoundTests.swift", "rounds")),
            ("scales".to_string(), at("RoundTests.swift", "scales")),
        ].into(),
        ..Default::default()
    }
}

#[test]
fn swift_lists_and_runs_xctest_and_swift_testing_untraced_by_exact_id() {
    let tracked: Vec<&str> = FILES.iter().map(|(f, _)| *f).collect();
    fixture("swift", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        for (file, text) in FILES {
            fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
            fs::write(top.join(file), text).unwrap();
        }
        let log = top.join("swift.log");
        let wrapper = top.join("swift-logged");
        fs::write(&wrapper, format!("#!/bin/sh\necho \"$*\" >> '{}'\nexec swift \"$@\"\n", log.display())).unwrap();
        fs::set_permissions(&wrapper, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        let mut config = ctx.config.runners[0].clone();
        config.program = Some(wrapper.to_string_lossy().into_owned());
        let jin = JinConfig { runners: vec![config.clone()], ..Default::default() };
        let tracer = tracer_fake::Fake::new([]);
        let ctx = Execution { config: &jin, tracer: &tracer, ..ctx };
        let ting = ting();
        fs::write(top.join("sample/Sources/Core/Extra.swift"), "public func extra() -> Int { 1 }\n").unwrap();
        let visible: std::collections::BTreeSet<String> = tracked.iter().map(|f| f.to_string()).chain(["sample/Sources/Core/Extra.swift".to_string()]).collect();
        let runner = Swift::new(ctx, &visible, Some(&ting), 3);
        let case = |id: &str| TestCase::parse(id, &config).unwrap();
        let found = runner.list(&config, "sample").unwrap();
        runner.prepare(&[(case(ID), Vec::new())], 3).unwrap();
        let mut tests = found.tests.clone();
        tests.sort();
        let mut want = [ID, BAD, MORE, TESTING, SCALES].map(String::from).to_vec();
        want.sort();
        assert_eq!(tests, want, "the extension's test is placed in the extension's file");
        let platform = ctx.evaluator.now(cjin_rows::DECL, "platform");
        assert!(found.rows.contains(&platform), "{:?}", found.rows);
        let result = runner.run(&case(ID)).unwrap();
        assert_passed(&result);
        assert!(result.rows.contains(&platform), "{:?}", result.rows);
        let (_, _, members) = result.group.clone().expect("the files the test target is built from");
        let source = ctx.evaluator.now(cjin_rows::WT, "sample/Sources/Core/Price.swift");
        assert!(members.contains(&source), "{members:?}");
        let new = ctx.evaluator.now(cjin_rows::WT, "sample/Sources/Core/Extra.swift");
        assert!(members.contains(&new), "a new source git can see is not among what the target is built from: {members:?}");
        assert!(!members.iter().any(|r| r.name.ends_with("Package.resolved") || r.name == "swift.log"), "{members:?}");
        assert!(!result.rows.iter().any(|r| r.kind == cjin_rows::WT), "an untraced run claims reads: {:?}", result.rows);
        match runner.run(&case(&format!("{ID}_missing"))) {
            Err(RunError::Pending { message, .. }) => assert!(message.contains("testCents_missing"), "{message}"),
            other => panic!("unknown test accepted: {other:?}"),
        }
        grouped::check_group(&runner, &config, ID, BAD);
        assert_passed(&runner.run(&case(MORE)).unwrap());
        assert_passed(&runner.run(&case(TESTING)).unwrap());
        let scales = runner.run(&case(SCALES)).unwrap();
        assert_passed(&scales);
        let listing = runner.list(&config, "sample/Tests/CoreTests/RoundTests.swift").unwrap();
        assert_eq!(listing.tests, [TESTING, SCALES], "a listing of one file names only its tests");
        assert!(runner.notes().iter().any(|n| n == cjin_runner_swift::UNTRACED), "{:?}", runner.notes());
        assert!(tracer.calls.lock().unwrap().is_empty(), "a Swift run was traced");
        assert!(!top.join("sample/.build").exists(), "SwiftPM built into the checkout");
        let calls = fs::read_to_string(&log).unwrap();
        assert!(calls.lines().any(|l| l.starts_with("build --build-tests --scratch-path") && l.ends_with("--jobs 3")),
            "the build before the listing did not get the jobs: {calls}");
        assert!(!calls.contains("--disable-sandbox"), "SwiftPM's sandbox was switched off: {calls}");
        assert_eq!(calls.lines().filter(|l| l.starts_with("build ")).count(), 1, "{calls}");
        fs::write(top.join(FILES[4].0), FILES[4].1.replace("n * 100)", "(n == 2 ? 0 : n * 100))")).unwrap();
        let edited = runner.run(&case(SCALES)).unwrap_err();
        assert!(matches!(&edited, RunError::Pending { message, tree_changed: true, .. } if message.contains("changed after the Swift build")), "{edited:?}");
        let rebuilt = Swift::new(ctx, &visible, Some(&ting), 1);
        let failing = rebuilt.run(&case(SCALES)).unwrap();
        assert_eq!(failing.outcome, "fail", "one argument failed: {}", failing.output);
        assert!(failing.output.contains("Expectation failed"), "{}", failing.output);
        let calls = fs::read_to_string(&log).unwrap();
        let folders: std::collections::BTreeSet<&str> = calls.lines().filter(|l| l.starts_with("build "))
            .filter_map(|l| l.split_whitespace().nth(3)).collect();
        assert_eq!(folders.len(), 2, "two invocations at once built into one folder: {calls}");
    });
}

#[test]
fn a_listed_test_ting_cannot_place_refuses_the_listing_naming_it() {
    let tracked: Vec<&str> = FILES.iter().map(|(f, _)| *f).collect();
    fixture("swift", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        for (file, text) in FILES {
            fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
            fs::write(top.join(file), text).unwrap();
        }
        let mut ting = ting();
        ting.declarations.remove("testMore");
        let visible = tracked.iter().map(|f| f.to_string()).collect();
        let runner = Swift::new(ctx, &visible, Some(&ting), 1);
        let Err(ListingError::Pending { message, .. }) = runner.list(&ctx.config.runners[0], "sample") else { panic!("the listing was accepted") };
        assert!(message.contains("CoreTests.PriceTests/testMore: Ting places no declaration of it"), "{message}");
    });
}

/// The k9 review: a listed id whose module is no test target's of the package is refused, never passed over.
#[test]
fn a_listed_id_no_test_target_explains_refuses_the_listing() {
    let tracked: Vec<&str> = FILES.iter().map(|(f, _)| *f).collect();
    fixture("swift", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        for (file, text) in FILES {
            fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
            fs::write(top.join(file), text).unwrap();
        }
        let wrapper = top.join("swift-ghost");
        fs::write(&wrapper, "#!/bin/sh\nif [ \"$1 $2\" = \"test list\" ]; then swift \"$@\" && echo Ghost.GhostTests/testNothing; exit $?; fi\nexec swift \"$@\"\n").unwrap();
        fs::set_permissions(&wrapper, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        let mut config = ctx.config.runners[0].clone();
        config.program = Some(wrapper.to_string_lossy().into_owned());
        let jin = JinConfig { runners: vec![config.clone()], ..Default::default() };
        let ctx = Execution { config: &jin, ..ctx };
        let ting = ting();
        let visible = tracked.iter().map(|f| f.to_string()).collect();
        let runner = Swift::new(ctx, &visible, Some(&ting), 1);
        let Err(ListingError::Pending { message, .. }) = runner.list(&config, "sample") else { panic!("an unexplained id was passed over") };
        assert!(message.contains("Ghost.GhostTests/testNothing") && message.contains("no test target"), "{message}");
    });
}
