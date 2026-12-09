use super::support::{check, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::{RunOptions, TestOutcome};
use std::fs;
use std::path::Path;
use std::process::Command;

fn swift_env(dir: &TempDir) -> Vec<(&'static str, String)> {
    let path = |name: &str| dir.outside(name).to_string_lossy().into_owned();
    // swift and SwiftPM put their file locks and TemporaryDirectory folders under TMPDIR and per-user
    // state under HOME; the check's env is set on top of the inherited environment, so these point into
    // the TempDir. The check uses the native build system: Swift Build gives compile tasks its own
    // environment, so swift-frontend would not see this TMPDIR.
    vec![
        ("HOME", path("home")),
        ("TMPDIR", path("tmp")),
        ("XDG_CONFIG_HOME", path("home/.config")),
        ("XDG_CACHE_HOME", path("home/.cache")),
        ("CLANG_MODULE_CACHE_PATH", path("clang-module-cache")),
    ]
}

#[test]
#[ignore = "zone-slow: builds and runs a real SwiftPM package; run by runners-zone-slow"]
fn swift_reports_tests_and_reruns_failed_names() {
    let dir = TempDir::new();
    let env = swift_env(&dir);
    for (_, folder) in &env {
        fs::create_dir_all(folder).unwrap();
    }
    let found = match Command::new("xcrun").args(["--find", "swift"]).envs(env.clone()).output() {
        Ok(output) if output.status.success() => output,
        Ok(output) => {
            eprintln!("xcrun could not find swift: {}", String::from_utf8_lossy(&output.stderr));
            return;
        }
        Err(error) => {
            eprintln!("xcrun is unavailable: {error}");
            return;
        }
    };
    let swift = String::from_utf8(found.stdout).unwrap();
    let swift = swift.trim();
    eprintln!("swift toolchain: {swift}");

    fs::create_dir_all(dir.path("Tests/SmokeTests")).unwrap();
    fs::write(dir.path("Package.swift"), r#"// swift-tools-version:6.0
import PackageDescription
let package = Package(name: "Smoke", targets: [.testTarget(name: "SmokeTests")])
"#).unwrap();
    fs::write(dir.path("Tests/SmokeTests/XC.swift"), r#"import XCTest
class XC: XCTestCase {
    func testPasses() { XCTAssertEqual(1 + 1, 2) }
    func testFails() { XCTAssertEqual(1, 2) }
}
"#).unwrap();
    fs::write(dir.path("Tests/SmokeTests/ST.swift"), r#"import Testing
@Test(arguments: [2, 3]) func even(n: Int) { #expect(n % 2 == 0) }
@Test func plain() { #expect(true) }
"#).unwrap();
    let build = dir.outside("build");
    let cache = dir.outside("swiftpm-cache");
    let config = dir.outside("swiftpm-config");
    let security = dir.outside("swiftpm-security");
    // SwiftPM keeps the compiler's module cache in the scratch folder, so a fresh scratch rebuilds the SDK's
    // Foundation, XCTest and Testing modules every run. One cache under cargo's test scratch
    // folder (CARGO_TARGET_TMPDIR) is reused across runs; the compiler keys its
    // entries by SDK and flags, so a reused entry is the same module a cold build would make.
    // The shared compiler module cache under CARGO_TARGET_TMPDIR is not a repository: it is the build's own scratch in
    // target/, which cargo made for test state that lasts across runs; it is keyed by SDK and flags, and cargo clean
    // removes it. The repository the test makes is still its own and is removed.
    let modules = Path::new(env!("CARGO_TARGET_TMPDIR")).join("swift-module-cache");
    let mut check = check(Kind::Test, Some("swift"), &[
        swift, "test", "--build-system", "native", "--disable-sandbox", "--scratch-path", build.to_str().unwrap(),
        "--cache-path", cache.to_str().unwrap(), "--config-path", config.to_str().unwrap(),
        "--security-path", security.to_str().unwrap(), "-Xswiftc", "-module-cache-path", "-Xswiftc",
        modules.to_str().unwrap(),
    ]);
    for (name, value) in env {
        check.env.insert(name.into(), value);
    }
    let path = std::env::join_paths(
        [Path::new(swift).parent().unwrap(), Path::new("/usr/bin"), Path::new("/bin"), Path::new("/usr/sbin"), Path::new("/sbin")],
    ).unwrap();
    check.env.insert("PATH".into(), path.into_string().unwrap());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "reason: {}; entries: {:?}", result.outcome.reason, result.entries);
    let mut entries: Vec<_> = result.entries.iter().map(|entry| (entry.name.as_str(), entry.outcome)).collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    assert_eq!(entries, vec![
        ("SmokeTests.XC/testFails", TestOutcome::Failed),
        ("SmokeTests.XC/testPasses", TestOutcome::Passed),
        ("even(n:) [n → 2]", TestOutcome::Passed),
        ("even(n:) [n → 3]", TestOutcome::Failed),
        ("plain()", TestOutcome::Passed),
    ], "reason: {}; entries: {:?}", result.outcome.reason, result.entries);

    let options = RunOptions {
        names: result.entries.iter().filter(|entry| entry.outcome == TestOutcome::Failed).map(|entry| entry.name.clone()).collect(),
        ..RunOptions::default()
    };
    let rerun = dir.run_with(&check, &options);
    assert_eq!(rerun.outcome.verdict, Verdict::Failed, "reason: {}; entries: {:?}", rerun.outcome.reason, rerun.entries);
    for (name, present) in [
        ("SmokeTests.XC/testPasses", false),
        ("plain()", false),
        ("SmokeTests.XC/testFails", true),
        ("even(n:) [n → 3]", true),
    ] {
        assert_eq!(rerun.entries.iter().any(|entry| entry.name == name), present, "reason: {}; entries: {:?}", rerun.outcome.reason, rerun.entries);
    }

    let versions = runners::tool_versions(&check, &dir.path(""));
    assert!(versions.get("swift").is_some_and(|version| version.as_bytes().first().is_some_and(u8::is_ascii_digit)), "versions: {versions:?}");
}
