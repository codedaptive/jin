// codechi:test validation
use super::*;
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn git(top: &Path, args: &[&str]) -> String {
    let output = Command::new("git").current_dir(top).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn swift_builds_in_separate_folders_and_reuses_the_base_cache() {
    let swift = Command::new("swift").arg("--version").output()
        .unwrap_or_else(|e| panic!("real swift is not available: {e}"));
    assert!(swift.status.success(), "real swift is not available: {}", String::from_utf8_lossy(&swift.stderr));

    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let first = home.join("first");
    let second = home.join("second");
    let state = home.join("state");
    fs::create_dir(&first).unwrap();
    let files = [
        ("apps/sample/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\nlet package = Package(name: \"Sample\", targets: [.testTarget(name: \"CoreTests\")])\n"),
        ("apps/sample/Tests/CoreTests/PriceTests.swift", "import XCTest\nfinal class PriceTests: XCTestCase { func testCents() { XCTAssertEqual(2, 2) } }\n"),
    ];
    for (file, text) in files {
        fs::create_dir_all(first.join(file).parent().unwrap()).unwrap();
        fs::write(first.join(file), text).unwrap();
    }
    git(&first, &["init", "-q"]);
    git(&first, &["add", "apps"]);
    git(&first, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "sample"]);
    let commit = git(&first, &["rev-parse", "HEAD"]);
    git(&home, &["clone", "-q", first.to_str().unwrap(), second.to_str().unwrap()]);

    let tracked: BTreeSet<String> = files.iter().map(|(file, _)| (*file).to_string()).collect();
    let tracer = tracer_fake::Fake::new([]);
    let mut ting = ting();
    for declarations in ting.declarations.values_mut() {
        for declaration in declarations {
            declaration.path = format!("apps/{}", declaration.path);
        }
    }
    let id = "r:apps/sample/Tests/CoreTests/PriceTests.swift::CoreTests.PriceTests/testCents";
    let mut scratch_paths = Vec::new();
    for (index, top) in [&first, &second].into_iter().enumerate() {
        let log = home.join(format!("swift-{index}.log"));
        let wrapper = home.join(format!("swift-{index}"));
        fs::write(&wrapper, format!("#!/bin/sh\necho \"$*\" >> '{}'\nif [ \"$1\" = build ]; then\n  prev=\n  for arg in \"$@\"; do\n    if [ \"$prev\" = --scratch-path ]; then\n      find \"$arg\" -type d -name 'CoreTests*.build' -print >> '{}' 2>/dev/null\n      break\n    fi\n    prev=\"$arg\"\n  done\nfi\nexec swift \"$@\"\n", log.display(), log.display())).unwrap();
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
        let mut runner_config = config("swift").runners.remove(0);
        runner_config.program = Some(wrapper.to_string_lossy().into_owned());
        runner_config.roots = vec!["apps/sample".into()];
        let config = JinConfig { runners: vec![runner_config.clone()], ..Default::default() };
        let evaluator = Evaluator::new(top).excluding(state.clone()).set_up().unwrap();
        let ctx = Execution { config: &config, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        tracer_fake::settle(top, None);
        let runner = Swift::new(ctx, Some(&ting)).with_base(Some(commit.clone()));
        let found = runner.list(&runner_config, "apps/sample").unwrap_or_else(|e| panic!("Swift build and list failed: {e:?}"));
        assert!(found.tests.iter().any(|found_id| found_id == id), "{:?}", found.tests);
        let case = TestCase::parse(id, &runner_config).unwrap();
        let result = runner.run(&case).unwrap();
        assert_passed(&result);
        assert!(!top.join("apps/sample/.build").exists(), "SwiftPM wrote into the checkout");
        let calls = fs::read_to_string(&log).unwrap();
        let build = calls.lines().find(|line| line.starts_with("build ")).expect("no Swift build was logged");
        let words: Vec<&str> = build.split_whitespace().collect();
        let scratch = PathBuf::from(words[words.iter().position(|word| *word == "--scratch-path").unwrap() + 1]);
        assert_eq!(scratch.parent().unwrap(), top.join(".git/ccjin"));
        assert!(scratch.is_dir());
        let cache = state.join("swift/package-cache");
        for call in calls.lines().filter(|line| !Path::new(line).is_absolute() && *line != "--version") {
            assert!(call.contains(&format!("--scratch-path {} --cache-path {}", scratch.display(), cache.display())), "{call}");
        }
        let members = &result.group.as_ref().unwrap().2;
        assert!(members.iter().any(|r| r.name.ends_with("PriceTests.swift")));
        for row in found.rows.iter().chain(&result.rows).chain(members) {
            assert!(!top.join(&row.name).starts_with(&scratch), "{row:?}");
        }
        assert!(!scratch.to_string_lossy().contains('%'), "scratch path {scratch:?}: {calls}");
        if index == 1 {
            assert_ne!(scratch, scratch_paths[0], "both checkouts used the same working folder");
            assert!(calls.lines().any(|line| Path::new(line).starts_with(&scratch) && (line.ends_with("/CoreTests.build") || line.ends_with("/CoreTests-p.build"))),
                "the second build did not start with the cached test target: {calls}");
            assert!(runner.notes().iter().any(|note| note.contains(&format!("started from the cache of commit {commit}"))), "{:?}", runner.notes());
        }
        drop(runner);
        assert!(state.join("swift/cache/apps+ssample").join(&commit).join(".cjin-origin").is_file(), "base cache missing for {commit}");
        assert!(!scratch.exists());
        scratch_paths.push(scratch);
    }
}
