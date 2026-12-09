//! Item 17: runners in the first build: `cargo`, `swift`, `pytest`, `go`, `vitest` and `junit`, each with a failing
//! and a passing case; and one check of kind `command`. Each runner gets two throwaway repositories with the same
//! check `unit`: in one its test passes (WANT is 4), in the other it fails (WANT is 5). A tool missing on this
//! machine is a failed check "not run", never a pass.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::support::{ccjin, new_repo, real_tool, receipt_files, run_case, Json, Ran, World};

struct Runner {
    name: &'static str,
    /// The programs the check needs from the test process's PATH (see `link_tools`); cargo is the world's shim
    /// already.
    tools: &'static [&'static str],
    /// The repository's files; WANT is the answer the test expects, WORLD_HOME the world's home folder.
    files: &'static [(&'static str, &'static str)],
    /// The test the failing run must name; empty for a command check, which has no test entries.
    test: &'static str,
}

/// new_repo always makes a Cargo package; an empty lib keeps it valid in the repositories of other languages.
const LIB: (&str, &str) = ("src/lib.rs", "");
const PY_IGNORE: (&str, &str) = (".gitignore", "target/\nout/\n__pycache__/\n.pytest_cache/\n");
const PY_TEST: (&str, &str) = ("test_sum.py", "def test_sum():\n    assert 2 + 2 == WANT\n");

/// The folders under the world's home the swift check's env names; SwiftPM falls back to /tmp when TMPDIR is not an
/// existing folder, so they are made before any check runs.
const SWIFT_DIRS: &[&str] = &[
    "swift/home",
    "swift/tmp",
    "swift/home/.cache",
    "swift/home/.config",
    "swift/home/.local/share",
    "swift/home/.local/state",
    "swift/clang-module-cache",
];

/// The command check: it passes when answer.txt's one line is 4.
#[cfg(not(windows))]
const COMMAND_CHECK: &str = "[[check]]\nid = \"unit\"\nkind = \"command\"\nrun = \"grep -qx 4 answer.txt\"\n";
/// Windows' form, with PowerShell for grep, which Windows does not have.
#[cfg(windows)]
const COMMAND_CHECK: &str = "[[check]]\nid = \"unit\"\nkind = \"command\"\nrun = [\"powershell\", \"-NoProfile\", \"-Command\", \"if ((Get-Content answer.txt) -ne '4') { exit 1 }\"]\n";

const RUNNERS: &[Runner] = &[
    Runner { name: "cargo", tools: &[], test: "t_sum", files: &[
        ("jin.toml", "[[check]]\nid = \"unit\"\nrun = \"cargo test\"\n"),
        ("src/lib.rs", "#[test]\nfn t_sum() {\n    assert_eq!(2 + 2, WANT);\n}\n"),
    ] },
    Runner { name: "swift", tools: &["swift"], test: "testSum", files: &[
        LIB,
        (".gitignore", "target/\nout/\n.build/\n.swiftpm/\n"),
        // The native build system, so swift-frontend uses this TMPDIR (Swift Build gives compile steps their own
        // environment). The caches, config, security, home, XDG homes and clang module cache are folders under the
        // world's home (SWIFT_DIRS makes all but the cache, config and security ones, which SwiftPM makes itself), so
        // nothing lands in the user temp area or ~/Library/Caches/org.swift.swiftpm. The module cache is the clang
        // module cache's folder, not each repository's .build, so the fail repository reuses the SDK modules the
        // pass repository built instead of building them again.
        ("jin.toml", "[[check]]\nid = \"unit\"\nrun = \"swift test --build-system native --cache-path WORLD_HOME/swift/cache --config-path WORLD_HOME/swift/config --security-path WORLD_HOME/swift/security -Xswiftc -module-cache-path -Xswiftc WORLD_HOME/swift/clang-module-cache\"\nenv = { HOME = \"WORLD_HOME/swift/home\", TMPDIR = \"WORLD_HOME/swift/tmp\", XDG_CACHE_HOME = \"WORLD_HOME/swift/home/.cache\", XDG_CONFIG_HOME = \"WORLD_HOME/swift/home/.config\", XDG_DATA_HOME = \"WORLD_HOME/swift/home/.local/share\", XDG_STATE_HOME = \"WORLD_HOME/swift/home/.local/state\", CLANG_MODULE_CACHE_PATH = \"WORLD_HOME/swift/clang-module-cache\" }\n"),
        ("Package.swift", "// swift-tools-version:5.5\nimport PackageDescription\n\nlet package = Package(name: \"Demo\", targets: [.target(name: \"Demo\"), .testTarget(name: \"DemoTests\", dependencies: [\"Demo\"])])\n"),
        ("Sources/Demo/Sum.swift", "public func sum(_ a: Int, _ b: Int) -> Int { a + b }\n"),
        ("Tests/DemoTests/SumTests.swift", "import XCTest\n@testable import Demo\n\nfinal class SumTests: XCTestCase {\n    func testSum() { XCTAssertEqual(sum(2, 2), WANT) }\n}\n"),
    ] },
    Runner { name: "pytest", tools: &["pytest", "python3"], test: "test_sum", files: &[
        LIB,
        PY_IGNORE,
        PY_TEST,
        ("jin.toml", "[[check]]\nid = \"unit\"\nrun = \"pytest -p no:cacheprovider\"\nenv = { PYTHONDONTWRITEBYTECODE = \"1\" }\n"),
    ] },
    Runner { name: "go", tools: &["go"], test: "TestSum", files: &[
        LIB,
        ("go.mod", "module demo\n\ngo 1.21\n"),
        ("sum.go", "package demo\n\nfunc Sum(a, b int) int { return a + b }\n"),
        ("sum_test.go", "package demo\n\nimport \"testing\"\n\nfunc TestSum(t *testing.T) {\n\tif Sum(2, 2) != WANT {\n\t\tt.Fatal(\"Sum(2, 2)\")\n\t}\n}\n"),
        // GOTOOLCHAIN=local and GOPROXY=off: go never fetches a toolchain or a module. The build cache, GOPATH (and
        // the module cache in it) and HOME, under which go keeps its telemetry and env file, are all folders under
        // the world's home, so those caches, its telemetry and its env file stay inside the throwaway world.
        ("jin.toml", "[[check]]\nid = \"unit\"\nrun = \"go test ./...\"\nenv = { GOTOOLCHAIN = \"local\", GOPROXY = \"off\", GOFLAGS = \"-mod=mod\", GOCACHE = \"WORLD_HOME/go-cache\", GOPATH = \"WORLD_HOME/go\", HOME = \"WORLD_HOME/go-home\" }\n"),
    ] },
    Runner { name: "vitest", tools: &["vitest", "node"], test: "sum_adds", files: &[
        LIB,
        (".gitignore", "target/\nout/\nnode_modules/\n"),
        ("package.json", "{ \"name\": \"demo\", \"private\": true, \"type\": \"module\" }\n"),
        ("sum.test.js", "test('sum_adds', () => {\n  expect(2 + 2).toBe(WANT);\n});\n"),
        ("jin.toml", "[[check]]\nid = \"unit\"\nrun = \"vitest run --globals\"\n"),
    ] },
    Runner { name: "junit", tools: &["pytest", "python3"], test: "test_sum", files: &[
        LIB,
        PY_IGNORE,
        PY_TEST,
        ("jin.toml", "[[check]]\nid = \"unit\"\nrun = \"pytest -p no:cacheprovider --junitxml=out/results.xml\"\nrunner = \"junit\"\nresults = \"out/results.xml\"\nenv = { PYTHONDONTWRITEBYTECODE = \"1\" }\n"),
    ] },
    Runner { name: "command", tools: &[], test: "", files: &[
        LIB,
        ("answer.txt", "WANT\n"),
        ("jin.toml", COMMAND_CHECK),
    ] },
];

#[test]
#[ignore = "acceptance: make accept"]
fn item_17_each_runner_passes_and_fails() {
    run_case(17, |w, c| {
        for dir in SWIFT_DIRS {
            let path = w.home.join(dir);
            fs::create_dir_all(&path).unwrap_or_else(|e| panic!("mkdir {}: {e}", path.display()));
        }
        for r in RUNNERS {
            if let Some(missing) = link_tools(w, r.tools) {
                c.check(false, &format!("{}: not run, {missing} is not on this machine", r.name));
                continue;
            }
            let ran = ccjin(w, &repo(w, r, "pass", "4"), &["run", "unit"]);
            let passed = tests_passed(&w.root.join(format!("{}-pass", r.name)));
            let counted = r.test.is_empty() || passed.is_some_and(|n| n >= 1.0);
            let ok = ran.code == Some(0) && line(&ran).contains("proven") && counted;
            let want = "want exit 0, proven, tests passed >= 1";
            c.check(ok, &format!("{} pass: {}{want}; saw passed {passed:?}, {}", r.name, gap(&ran), saw(&ran)));

            let ran = ccjin(w, &repo(w, r, "fail", "5"), &["run", "unit"]);
            let ok = ran.code == Some(1) && line(&ran).contains("failed") && ran.stdout.contains(r.test);
            let want = format!("want exit 1, failed, names {:?}", r.test);
            c.check(ok, &format!("{} fail: {}{want}; saw {}", r.name, gap(&ran), saw(&ran)));
        }
    });
}

/// Finds each tool's real program on the test process's PATH and links it into the world's bin; the first tool not on
/// this machine, if any.
fn link_tools(w: &World, tools: &[&str]) -> Option<String> {
    let path = env::var_os("PATH").unwrap_or_default();
    for tool in tools {
        let Some(found) = real_tool(tool, &path) else { return Some(tool.to_string()) };
        link(w, tool, &found);
    }
    None
}

/// A symlink `bin/<tool>` to the real program, so the check runs it and not a codeteam slot shim earlier on PATH.
#[cfg(not(windows))]
fn link(w: &World, tool: &str, found: &Path) {
    let link: PathBuf = w.bin.join(tool);
    if !link.exists() {
        std::os::unix::fs::symlink(found, &link).unwrap_or_else(|e| panic!("link {}: {e}", link.display()));
    }
}

/// Nothing on Windows: a symlink there needs a privilege the test may not have, and a copy of a program can lose the
/// files beside it that it loads. The check's PATH ends with the test process's PATH, where `found` is, and a slot
/// shim, a sh script with no PATHEXT extension, is never a program there.
#[cfg(windows)]
fn link(_: &World, _: &str, _: &Path) {}

/// The repository `<runner>-<label>`, its files with WANT and WORLD_HOME filled in.
fn repo(w: &World, r: &Runner, label: &str, want: &str) -> PathBuf {
    let home = w.home.display().to_string();
    // A backslash in a TOML string starts an escape: Windows' paths go in with forward slashes, which it reads too.
    #[cfg(windows)]
    let home = home.replace('\\', "/");
    let files: Vec<(&str, String)> =
        r.files.iter().map(|(rel, text)| (*rel, text.replace("WANT", want).replace("WORLD_HOME", &home))).collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(rel, text)| (*rel, text.as_str())).collect();
    new_repo(w, &format!("{}-{label}", r.name), &files)
}

/// `tests.passed` of the check's last receipt; None when there is no receipt or no such number.
fn tests_passed(repo: &Path) -> Option<f64> {
    let file = receipt_files(repo, "unit").pop()?;
    let json = Json::parse(&fs::read_to_string(file).ok()?).ok()?;
    json.get("tests")?.get("passed")?.as_f64()
}

/// The report's line for the check `unit`; empty when there is none.
fn line(ran: &Ran) -> &str {
    ran.stdout.lines().find(|l| l.starts_with("unit")).unwrap_or("")
}

/// The reason first when ccjin has no runner for the check: exit 3 is a runner gap, not a pass.
fn gap(ran: &Ran) -> &'static str {
    if ran.code == Some(3) { "runner gap (not available, exit 3): " } else { "" }
}

/// The exit code (or "killed or past the case's limit" when there is none) and the check's line, or else the last
/// line of stderr, where ccjin's latest "still running" progress line shows how far the run got; kept to 90 chars.
fn saw(ran: &Ran) -> String {
    let text = Some(line(ran)).filter(|l| !l.is_empty()).or_else(|| ran.stderr.lines().last()).unwrap_or("");
    let text = text.chars().take(90).collect::<String>();
    match ran.code {
        Some(code) => format!("exit {code}, {text:?}"),
        None => format!("killed or past the case's limit, {text:?}"),
    }
}
