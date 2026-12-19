// codechi:test rit
mod build_fails;
mod build_folders;
mod fake;
mod holders_ask_ting_nothing;
mod k12;
mod k13;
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
        let jin = JinConfig {
            runners: vec![config.clone()], caller_env: vec!["FEATURE".into(), "SSH_AUTH_SOCK".into()], ..Default::default()
        };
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
        for name in ["FEATURE", "SSH_AUTH_SOCK"] {
            assert!(result.rows.contains(&ctx.evaluator.now(cjin_rows::ENV, name)), "{name}: {:?}", result.rows);
        }
        assert!(result.rows.contains(&platform), "{:?}", result.rows);
        let (_, _, members) = result.group.clone().expect("the files the test target is built from");
        let source = ctx.evaluator.now(cjin_rows::WT, "sample/Sources/Core/Price.swift");
        assert!(members.contains(&source), "{members:?}");
        let new = ctx.evaluator.now(cjin_rows::WT, "sample/Sources/Core/Extra.swift");
        assert!(members.contains(&new), "a new source git can see is not among what the target is built from: {members:?}");
        assert!(!members.iter().any(|r| r.name.ends_with("Package.resolved") || r.name == "swift.log"), "{members:?}");
        assert!(!result.rows.iter().any(|r| r.kind == cjin_rows::WT), "an untraced run claims reads: {:?}", result.rows);
        match runner.run(&case(&format!("{ID}_missing"))) {
            Err(RunError::Gone { message }) => assert!(message.contains("testCents_missing"), "{message}"),
            other => panic!("expected a gone test: {other:?}"),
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

/// Ruling 81: a test Ting cannot place does not stop the listing. It belongs to its test target as a whole: its file
/// is the target's folder with a trailing `/`, and it runs by its Swift id. A declaration Ting gives in one of the
/// target's resources is no placement (the k12 review): a test Ting places in a source and in a resource is the
/// source's, and one it places only in a resource is unplaced.
#[test]
fn r81_a_test_ting_cannot_place_is_listed_as_its_targets_and_runs() {
    let tracked: Vec<&str> = FILES.iter().map(|(f, _)| *f).collect();
    fixture("swift", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        for (file, text) in FILES {
            fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
            fs::write(top.join(file), text).unwrap();
        }
        let mut ting = ting();
        ting.declarations.remove("testMore");
        let resource = Declaration { path: "sample/Tests/CoreTests/input".into(), qualified: "PriceTests::testBad".into() };
        ting.declarations.insert("testBad".into(), vec![resource.clone()]);
        ting.declarations.get_mut("testCents").unwrap().push(Declaration { qualified: "PriceTests::testCents".into(), ..resource });
        let visible = tracked.iter().map(|f| f.to_string()).collect();
        let runner = Swift::new(ctx, &visible, Some(&ting), 1);
        let config = &ctx.config.runners[0];
        let found = runner.list(config, "sample").unwrap_or_else(|e| panic!("the listing was refused: {e:?}"));
        let unplaced = |name: &str| format!("r:sample/Tests/CoreTests/::CoreTests.PriceTests/{name}");
        let mut want = [ID.to_string(), TESTING.into(), SCALES.into(), unplaced("testMore"), unplaced("testBad")];
        want.sort();
        let mut tests = found.tests.clone();
        tests.sort();
        assert_eq!(tests, want);
        let case = TestCase::parse(&unplaced("testMore"), config).unwrap();
        assert_eq!(case.file(), "sample/Tests/CoreTests/");
        assert_passed(&runner.run(&case).unwrap_or_else(|e| panic!("{e:?}")));
        let one = runner.list(config, "sample/Tests/CoreTests/RoundTests.swift").unwrap();
        let mut named = one.tests.clone();
        named.sort();
        let mut want = vec![TESTING.to_string(), SCALES.into(), unplaced("testMore"), unplaced("testBad")];
        want.sort();
        assert_eq!(named, want, "a listing of one file names its tests and those of its target as a whole (ruling 81)");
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

/// Item 6 (the k10 review): what a Swift test target is built from follows SwiftPM. A resource folder covers every
/// file in it; a product is taken from the package its dependency names (package `b`'s `Util`, never package `c`'s
/// product of the same name); a `Package.resolved` that `jin.toml` declares `outside` is covered too.
#[test]
fn what_a_swift_target_is_built_from_follows_swiftpm() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let files: [(&str, &str); 9] = [
        ("app/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"app\",\n    \
            dependencies: [.package(path: \"../b\"), .package(path: \"../c\")],\n    targets: [\n        .target(name: \"A\", dependencies: \
            [.product(name: \"Util\", package: \"b\"), .product(name: \"Other\", package: \"c\")]),\n        .testTarget(name: \"ATests\", \
            dependencies: [\"A\"], resources: [.copy(\"Fixtures\")]),\n    ]\n)\n"),
        ("app/Package.resolved", "{\n  \"pins\" : [ ],\n  \"version\" : 2\n}\n"),
        ("app/Sources/A/A.swift", "import Util\nimport Other\npublic func a() -> Int { b() + o() }\n"),
        ("app/Tests/ATests/ATests.swift", "// codechi:test zut\nimport XCTest\n@testable import A\n\nfinal class ATests: XCTestCase {\n    \
            func testA() { XCTAssertEqual(a(), 4) }\n}\n"),
        ("app/Tests/ATests/Fixtures/data.txt", "data\n"),
        ("b/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(name: \"b\", products: \
            [.library(name: \"Util\", targets: [\"Util\"])], targets: [.target(name: \"Util\")])\n"),
        ("b/Sources/Util/U.swift", "public func b() -> Int { 1 }\n"),
        ("c/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(name: \"c\", products: \
            [.library(name: \"Util\", targets: [\"CUtil\"]), .library(name: \"Other\", targets: [\"Other\"])], targets: \
            [.target(name: \"CUtil\"), .target(name: \"Other\")])\n"),
        ("c/Sources/Other/O.swift", "public func o() -> Int { 3 }\n"),
    ];
    for (file, text) in files {
        fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
        fs::write(top.join(file), text).unwrap();
    }
    fs::create_dir_all(top.join("c/Sources/CUtil")).unwrap();
    fs::write(top.join("c/Sources/CUtil/U.swift"), "public func c() -> Int { 2 }\n").unwrap();
    let mut tracked: std::collections::BTreeSet<String> = files.iter().map(|(f, _)| f.to_string()).collect();
    tracked.insert("c/Sources/CUtil/U.swift".into());
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).with_outside(&["app/Package.resolved".to_string()]);
    let runner_config = RunnerConfig { name: "r".into(), kind: "swift".into(), roots: vec!["app".into()], program: None };
    let config = JinConfig { runners: vec![runner_config.clone()], ..Default::default() };
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let at = vec![Declaration { path: "app/Tests/ATests/ATests.swift".into(), qualified: "ATests::testA".into() }];
    let ting = ting_fake::Fake { declarations: [("testA".to_string(), at)].into(), ..Default::default() };
    let runner = Swift::new(ctx, &tracked, Some(&ting), 2);
    let case = TestCase::parse("r:app/Tests/ATests/ATests.swift::ATests.ATests/testA", &runner_config).unwrap();
    let result = runner.run(&case).unwrap();
    assert_passed(&result);
    let (_, _, members) = result.group.clone().expect("the files the test target is built from");
    let names: Vec<&str> = members.iter().map(|r| r.name.as_str()).collect();
    let mut wrong = Vec::new();
    for (file, why) in [
        ("app/Tests/ATests/Fixtures/data.txt", "a file of a resource folder is not covered"),
        ("b/Sources/Util/U.swift", "the product the dependency names is not covered"),
        ("c/Sources/Other/O.swift", "a product of another local package is not covered"),
        ("app/Package.resolved", "a Package.resolved jin.toml declares is not covered"),
    ] {
        if !names.contains(&file) {
            wrong.push(why);
        }
    }
    if names.contains(&"c/Sources/CUtil/U.swift") {
        wrong.push("a product of the same name from a package the dependency does not name is covered");
    }
    assert!(wrong.is_empty(), "{wrong:?}: {names:?}");
}

/// Ruling 73: a Swift run that ends before every asked test ends (a test exits the process) keeps the failure XCTest
/// reported, in its place; the test with no end runs again alone.
#[test]
fn swift_keeps_a_reported_failure_when_the_run_ends_early() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let files: [(&str, &str); 3] = [
        ("app/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(name: \"app\", targets: \
            [.target(name: \"A\"), .testTarget(name: \"ATests\", dependencies: [\"A\"])])\n"),
        ("app/Sources/A/A.swift", "public func a() -> Int { 1 }\n"),
        ("app/Tests/ATests/ATests.swift", "// codechi:test zut\nimport XCTest\n@testable import A\n\nfinal class ATests: XCTestCase {\n    \
            func testA() { XCTFail(\"only_bad\") }\n    func testB() { exit(3) }\n}\n"),
    ];
    for (file, text) in files {
        fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
        fs::write(top.join(file), text).unwrap();
    }
    let tracked: std::collections::BTreeSet<String> = files.iter().map(|(f, _)| f.to_string()).collect();
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let runner_config = RunnerConfig { name: "r".into(), kind: "swift".into(), roots: vec!["app".into()], program: None };
    let config = JinConfig { runners: vec![runner_config.clone()], ..Default::default() };
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let ting = ting_fake::Fake::default();
    let runner = Swift::new(ctx, &tracked, Some(&ting), 2);
    let case = |name: &str| TestCase::parse(&format!("r:app/Tests/ATests/ATests.swift::ATests.ATests/{name}"), &runner_config).unwrap();
    let (a, b) = (case("testA"), case("testB"));
    match runner.run_file(&[&a, &b]) {
        Err(RunError::Partial(kept)) => {
            assert_eq!(kept[0].as_ref().map(|r| r.outcome.as_str()), Some("fail"), "{kept:?}");
            assert!(kept[1].is_none(), "{kept:?}");
        }
        other => panic!("the failure XCTest reported was lost: {other:?}"),
    }
}
