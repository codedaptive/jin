// codechi:test zit
use super::*;
use cjin_ting::{NotReady, Passage, Reach, TestFile, Ting, TingError};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting {
    fake: ting_fake::Fake,
    calls: AtomicUsize,
}

impl Ting for Counting {
    fn ready(&self) -> Result<(), NotReady> { self.fake.ready() }
    fn check_fresh(&self) -> Result<(), TingError> { self.fake.check_fresh() }
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { self.fake.test_files() }
    fn reach(&self, changed: &[String]) -> Result<Reach, TingError> { self.fake.reach(changed) }
    fn passage(&self, test: &str, zone_paths: &[String]) -> Result<Passage, TingError> {
        self.fake.passage(test, zone_paths)
    }
    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, TingError> {
        self.fake.dependents(files, among)
    }
    fn declared(&self, name: &str) -> Result<Vec<Declaration>, TingError> { self.fake.declared(name) }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.fake.declared_all(names, under)
    }
    fn mentioned_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        self.fake.mentioned_all(names, under)
    }
}

const FILES: [(&str, &str); 4] = [
    ("sample/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\nlet package = Package(name: \"Sample\", targets: [.target(name: \"Core\"), .testTarget(name: \"CoreTests\", dependencies: [\"Core\"])])\n"),
    ("sample/Sources/Core/Core.swift", "public func total(_ items: [Int]) -> Int { items.reduce(0, +) * 100 }\n"),
    ("sample/Tests/CoreTests/LevelTests.swift", "import XCTest\n@testable import Core\nfinal class LevelTests: XCTestCase { func testTotal() { XCTAssertEqual(total([1]), 100) } }\n"),
    ("sample/Tests/CoreTests/PassageTests.swift", r####"import Testing
import Foundation
@testable import Core

@Suite("Passages")
struct PassageTests {
    private struct Row: Decodable {
        let body: String; let budget: Int
    }
    @Test func explicitFirst() throws {
        #expect(total([1]) == 100)
    }
    @Test func sampleKept() throws {
        let rows = try JSONDecoder().decode([Row].self, from: Data(Self.oracle.utf8))
        #expect(rows.count == 2)
    }
    private static let oracle = #"""
[
{"body":"# A\n\ntext","budget":10},
{"body":" \r\n\t","budget":1}
]
"""#
}
"####),
];

#[test]
fn swift_keeps_declared_names_for_whole_target_tests_and_planning() {
    let tracked: Vec<&str> = FILES.iter().map(|(file, _)| *file).collect();
    fixture("swift", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        for (file, text) in FILES {
            fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
            fs::write(top.join(file), text).unwrap();
        }
        let at = |file: &str, qualified: &str| vec![Declaration {
            path: format!("sample/Tests/CoreTests/{file}"), qualified: qualified.into(),
        }];
        let counting = Counting {
            fake: ting_fake::Fake {
                declarations: [
                    ("testTotal".into(), at("LevelTests.swift", "LevelTests::testTotal")),
                    ("explicitFirst".into(), at("PassageTests.swift", "explicitFirst")),
                    ("sampleKept".into(), at("PassageTests.swift", "sampleKept")),
                ].into(),
                ..Default::default()
            },
            calls: AtomicUsize::new(0),
        };
        let visible = tracked.iter().map(|file| file.to_string()).collect();
        let config = &ctx.config.runners[0];
        let runner = Swift::new(ctx, &visible, Some(&counting), 1);
        let found = runner.list(config, "sample").unwrap();
        let mut tests = found.tests;
        tests.sort();
        assert_eq!(tests, [
            "r:sample/Tests/CoreTests/::CoreTests.PassageTests/explicitFirst()",
            "r:sample/Tests/CoreTests/::CoreTests.PassageTests/sampleKept()",
            "r:sample/Tests/CoreTests/LevelTests.swift::CoreTests.LevelTests/testTotal",
        ]);
        let ids = [
            "r:sample/Tests/CoreTests/::CoreTests.PassageTests/explicitFirst()",
            "r:sample/Tests/CoreTests/::CoreTests.PassageTests/sampleKept()",
        ];
        for id in ids {
            let case = TestCase::parse(id, config).unwrap();
            assert_eq!(runner.may_hold(&case, "sample/Tests/CoreTests/PassageTests.swift"), Some(true), "PassageTests: {id}");
            assert_eq!(runner.may_hold(&case, "sample/Tests/CoreTests/LevelTests.swift"), Some(false), "LevelTests: {id}");
            assert_eq!(runner.holder_of(&case).as_deref(), Some("sample/Tests/CoreTests/PassageTests.swift"), "holder: {id}");
            assert_eq!(runner.stored_file_of(&case), Ok(Some("sample/Tests/CoreTests/PassageTests.swift".into())), "stored: {id}");
        }
        assert_eq!(counting.calls.load(Ordering::SeqCst), 1);
        let plan = Swift::new(ctx, &visible, Some(&counting), 1).planning();
        for id in ids {
            let case = TestCase::parse(id, config).unwrap();
            assert_eq!(plan.may_hold(&case, "sample/Tests/CoreTests/PassageTests.swift"), Some(true), "plan PassageTests: {id}");
            assert_eq!(plan.may_hold(&case, "sample/Tests/CoreTests/LevelTests.swift"), Some(false), "plan LevelTests: {id}");
            assert_eq!(plan.holder_of(&case).as_deref(), Some("sample/Tests/CoreTests/PassageTests.swift"), "plan holder: {id}");
            assert_eq!(plan.stored_file_of(&case), Ok(Some("sample/Tests/CoreTests/PassageTests.swift".into())), "plan stored: {id}");
        }
        assert_eq!(counting.calls.load(Ordering::SeqCst), 1);
        let never = TestCase::parse("r:sample/Tests/CoreTests/::CoreTests.PassageTests/never()", config).unwrap();
        assert_eq!(plan.holder_of(&never), None);
    });
}
