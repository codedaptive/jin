// codechi:test zit
use super::*;
use cjin_rows::RowSource;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

const FALLBACK: &str = "Swift builds use Jin's state folder";

fn git(top: &Path, args: &[&str]) -> String {
    let output = Command::new("git").current_dir(top).args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null").output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

fn run_from_checkout(worktree: bool, ignored: bool) {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let first = home.join("first");
    let state = home.join("state");
    fs::create_dir(&first).unwrap();
    let files = [
        ("sample/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\nlet package = Package(name: \"Sample\", targets: [.testTarget(name: \"FinderTests\")])\n"),
        ("sample/Tests/FinderTests/FinderTests.swift", r#"import Foundation
import XCTest
final class FinderTests: XCTestCase {
    func testFindMarker() {
        var current = Bundle(for: Self.self).bundleURL
        var found: URL?
        while true {
            let marker = current.appendingPathComponent("sample/Fixtures/marker.txt")
            if FileManager.default.fileExists(atPath: marker.path) { found = marker; break }
            let parent = current.deletingLastPathComponent()
            if parent.path == current.path { break }
            current = parent
        }
        XCTAssertNotNil(found)
    }
}
"#),
        ("sample/Fixtures/marker.txt", "tracked marker\n"),
    ];
    for (path, text) in files {
        fs::create_dir_all(first.join(path).parent().unwrap()).unwrap();
        fs::write(first.join(path), text).unwrap();
    }
    if ignored { fs::write(first.join(".gitignore"), ".build/\n").unwrap(); }
    git(&first, &["init", "-q"]);
    git(&first, &["add", "."]);
    git(&first, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "sample"]);
    let top = if worktree {
        let checkout = home.join("checkout");
        git(&first, &["worktree", "add", "-q", "--detach", checkout.to_str().unwrap()]);
        let git_dir = PathBuf::from(git(&checkout, &["rev-parse", "--absolute-git-dir"]));
        fs::write(git_dir.join("ccjin"), "not a folder\n").unwrap();
        checkout
    } else { first };
    tracer_fake::settle(&top, Some(state.as_path()));
    let tracked: BTreeSet<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    let tracer = tracer_fake::Fake::new([]);
    let mut ting = ting_fake::Fake::default();
    ting.declarations.insert("testFindMarker".into(), vec![Declaration {
        path: "sample/Tests/FinderTests/FinderTests.swift".into(),
        qualified: "FinderTests::testFindMarker".into(),
    }]);
    let runner_config = config("swift").runners.remove(0);
    let config = JinConfig { runners: vec![runner_config.clone()], ..Default::default() };
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let runner = Swift::new(ctx, Some(&ting));
    let id = "r:sample/Tests/FinderTests/FinderTests.swift::FinderTests.FinderTests/testFindMarker";
    let listing = runner.list(&runner_config, "sample").unwrap();
    assert!(listing.tests.iter().any(|test| test == id), "{:?}", listing.tests);
    let count = runner.notes().iter().filter(|n| n.starts_with(FALLBACK)).count();
    if worktree && !ignored {
        assert_eq!(count, 1, "{:?}", runner.notes());
        assert!(state.join("swift/work").is_dir());
        drop(runner);
        assert_eq!(git(&top, &["status", "--porcelain"]), "");
        return;
    }
    assert_eq!(count, 0, "{:?}", runner.notes());
    let case = TestCase::parse(id, &runner_config).unwrap();
    let result = runner.run(&case).unwrap();
    assert_passed(&result);
    if worktree {
        let under_build = fs::read_dir(top.join(".build")).unwrap()
            .any(|entry| entry.unwrap().file_name().to_string_lossy().starts_with("ccjin-"));
        assert!(under_build, "the build is not under the checkout's .build");
    }
    let (_, _, members) = result.group.as_ref().unwrap();
    assert!(members.contains(&evaluator.now(cjin_rows::WT, "sample/Tests/FinderTests/FinderTests.swift")), "{members:?}");
    assert!(result.untracked.is_empty(), "{:?}", result.untracked);
    assert_eq!(git(&top, &["status", "--porcelain"]), "");
    drop(runner);
    assert_eq!(git(&top, &["status", "--porcelain"]), "");
}

#[test]
fn swift_finds_checkout_from_git_directory_build() { run_from_checkout(false, false); }

#[test]
fn swift_finds_checkout_from_ignored_worktree_build() { run_from_checkout(true, true); }

#[test]
fn swift_says_once_when_it_cannot_place_the_build_in_the_checkout() { run_from_checkout(true, false); }
