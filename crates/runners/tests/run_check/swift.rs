use super::support::{check, require_tool, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::{RunOptions, TestOutcome};
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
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
#[ignore = "zone-swift: builds and runs a real SwiftPM package; run by runners-zone-swift"]
fn swift_reports_tests_and_reruns_failed_names() {
    let dir = TempDir::new();
    let env = swift_env(&dir);
    for (_, folder) in &env {
        fs::create_dir_all(folder).unwrap();
    }
    require_tool("xcrun");
    require_tool("swift");
    let found = Command::new("xcrun").args(["--find", "swift"]).envs(env.clone()).output().unwrap();
    assert!(
        found.status.success(),
        "could not finish: xcrun could not find swift: {}",
        String::from_utf8_lossy(&found.stderr)
    );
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
    // SwiftPM keeps the compiler's module cache in its scratch folder, so a fresh scratch would rebuild the SDK's
    // Foundation, XCTest and Testing modules every run; this cache lives outside it and is reused across runs. It sits
    // under CARGO_TARGET_TMPDIR, cargo's test scratch in target/, which cargo clean removes; it is not a repository.
    // Its entries record absolute paths, so it is keyed by a hash of this crate's absolute path: a folder whose cargo
    // target was copied from another builds its own cache. Within it the compiler keys entries by SDK and flags, so a
    // reused entry is the same module a cold build would make.
    let mut hasher = DefaultHasher::new();
    env!("CARGO_MANIFEST_DIR").hash(&mut hasher);
    let modules = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("swift-module-cache")
        .join(format!("{:016x}", hasher.finish()));
    let mut check = check(Kind::Test, Some("swift"), &[
        swift, "test", "--build-system", "native", "--disable-sandbox", "--scratch-path", build.to_str().unwrap(),
        "--cache-path", cache.to_str().unwrap(), "--config-path", config.to_str().unwrap(),
        "--security-path", security.to_str().unwrap(), "-Xswiftc", "-module-cache-path", "-Xswiftc",
        modules.to_str().unwrap(),
    ]);
    for (name, value) in env {
        check.env.insert(name.into(), value);
    }
    let path = std::env::join_paths([
        Path::new(swift).parent().unwrap(),
        Path::new("/usr/bin"),
        Path::new("/bin"),
        Path::new("/usr/sbin"),
        Path::new("/sbin"),
    ])
    .unwrap();
    check.env.insert("PATH".into(), path.into_string().unwrap());

    let result = dir.run(&check);
    assert_eq!(
        result.outcome.verdict,
        Verdict::Failed,
        "reason: {}; entries: {:?}",
        result.outcome.reason,
        result.entries
    );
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
        names: result
            .entries
            .iter()
            .filter(|entry| entry.outcome == TestOutcome::Failed)
            .map(|entry| entry.name.clone())
            .collect(),
        ..RunOptions::default()
    };
    let rerun = dir.run_with(&check, &options);
    assert_eq!(
        rerun.outcome.verdict,
        Verdict::Failed,
        "reason: {}; entries: {:?}",
        rerun.outcome.reason,
        rerun.entries
    );
    for (name, present) in [
        ("SmokeTests.XC/testPasses", false),
        ("plain()", false),
        ("SmokeTests.XC/testFails", true),
        ("even(n:) [n → 3]", true),
    ] {
        assert_eq!(
            rerun.entries.iter().any(|entry| entry.name == name),
            present,
            "reason: {}; entries: {:?}",
            rerun.outcome.reason,
            rerun.entries
        );
    }

    let versions = runners::tool_versions(&check, &dir.path(""));
    assert!(
        versions.get("swift").is_some_and(|version| version.as_bytes().first().is_some_and(u8::is_ascii_digit)),
        "versions: {versions:?}"
    );
}
