// codechi:test zit
use super::*;
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn git(top: &Path, args: &[&str]) {
    let output = Command::new("git").current_dir(top).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn swift_tests_find_the_executable_products_beside_the_test_bundle() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let first = home.join("first");
    let state = home.join("state");
    fs::create_dir(&first).unwrap();
    let files = [
        ("app/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\nlet package = Package(name: \"app\", products: [.executable(name: \"tool\", targets: [\"tool\"])], targets: [.executableTarget(name: \"tool\"), .testTarget(name: \"ToolTests\", dependencies: [\"tool\"])])\n"),
        ("app/Sources/tool/main.swift", "print(\"hello\")\n"),
        ("app/Tests/ToolTests/ToolTests.swift", r#"import Foundation
import Testing
@testable import tool

@Suite struct BinaryTests {
    static func binaryPath() -> String? {
        let args = CommandLine.arguments
        guard let index = args.firstIndex(of: "--test-bundle-path"), index + 1 < args.count else { return nil }
        var path = URL(fileURLWithPath: args[index + 1])
        while !path.lastPathComponent.hasSuffix(".xctest") {
            let parent = path.deletingLastPathComponent()
            guard parent.path != path.path else { return nil }
            path = parent
        }
        let candidate = path.deletingLastPathComponent().appendingPathComponent("tool").path
        return FileManager.default.isExecutableFile(atPath: candidate) ? candidate : nil
    }

    @Test func runsTool() throws {
        let tool = try #require(Self.binaryPath(), "arguments: \(CommandLine.arguments)")
        let process = Process()
        let output = Pipe()
        process.executableURL = URL(fileURLWithPath: tool)
        process.standardOutput = output
        try process.run()
        let data = output.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        #expect(process.terminationStatus == 0)
        #expect(String(data: data, encoding: .utf8) == "hello\n")
    }
}
"#),
    ];
    for (file, text) in files {
        fs::create_dir_all(first.join(file).parent().unwrap()).unwrap();
        fs::write(first.join(file), text).unwrap();
    }
    git(&first, &["init", "-q"]);
    git(&first, &["add", "app"]);
    git(&first, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "app"]);
    let commit = super::build_folders::git(&first, &["rev-parse", "HEAD"]);
    tracer_fake::settle(&first, Some(state.as_path()));
    let tracked: BTreeSet<String> = files.iter().map(|(file, _)| (*file).to_owned()).collect();
    let ting = ting_fake::Fake::default();
    let log = home.join("swift.log");
    let wrapper = home.join("swift");
    fs::write(&wrapper, format!(r##"#!/bin/sh
echo "$*" >> '{}'
if [ "$1" = build ]; then
    scratch=
    prev=
    for arg in "$@"; do
        if [ "$prev" = --scratch-path ]; then scratch="$arg"; break; fi
        prev="$arg"
    done
    swift "$@"
    status=$?
    echo "find $scratch -name tool -type f:" >> '{}'
    find "$scratch" -name tool -type f -print >> '{}' 2>&1
    exit "$status"
fi
exec swift "$@"
"##, log.display(), log.display(), log.display())).unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
    let runner_config = RunnerConfig { name: "r".into(), kind: "swift".into(), roots: vec!["app".into()], program: Some(wrapper.to_string_lossy().into_owned()) };
    let config = JinConfig { runners: vec![runner_config.clone()], ..Default::default() };
    let evaluator = Evaluator::new(&first).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let runner = Swift::new(ctx, Some(&ting)).with_base(Some(commit));
    let case = TestCase::parse("r:app/Tests/ToolTests/ToolTests.swift::ToolTests.BinaryTests/runsTool()", &runner_config).unwrap();
    let result = runner.run(&case).unwrap_or_else(|e| panic!("checkout: {e:?}\n{}", fs::read_to_string(&log).unwrap_or_default()));
    let calls = fs::read_to_string(&log).unwrap_or_default();
    assert_eq!(result.outcome, "pass", "checkout: {}\n{}\n{calls}", result.why, result.output);
    assert_passed(&result);
    assert!(!first.join("app/.build").exists(), "SwiftPM wrote into checkout\n{calls}");
}
