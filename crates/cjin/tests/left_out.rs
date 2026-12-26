// codechi:test rit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use scratch_ting::ScratchTing;
use std::fs;
use std::path::Path;
use std::process::Command;

fn workspace(top: &Path) {
    let write = |path: &str, text: &str| {
        let path = top.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write("jin.toml", "levels = ['zut', 'zit', 'rit']\n\n[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['crates/a']\n\n\
        [[zone]]\nname = 'a'\npaths = ['crates/a']\n");
    write(".gitignore", ".ccting/\ntarget/\n");
    write("Cargo.toml", "[workspace]\nmembers = ['crates/a']\nresolver = '2'\n");
    write("Cargo.lock", "version = 4\n\n[[package]]\nname = \"a\"\nversion = \"0.1.0\"\n");
    write("crates/a/Cargo.toml", "[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n");
    write("crates/a/src/lib.rs", "pub fn one() -> u8 { 1 }\n");
    write("crates/a/tests/value.rs", "// codechi:test zut\n#[test]\nfn one() { assert!(a::one() > 0); }\n");
}

fn git(top: &Path, args: &[&str]) -> String {
    let out = Command::new("git").current_dir(top).args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn commit_workspace(top: &Path) {
    git(top, &["init", "-q", "-b", "main"]);
    git(top, &["add", "-A"]);
    git(top, &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]);
}

fn sparse_repo(top: &Path) {
    workspace(top);
    fs::create_dir_all(top.join("zone/left")).unwrap();
    fs::write(top.join("zone/left/data.txt"), "data").unwrap();
    fs::write(top.join("crates/a/build.rs"), "fn main() {\n    assert!(std::path::Path::new(\"../../jin.toml\").is_file());\n    \
        let _ = std::fs::read_dir(\"../../zone/left\");\n}\n").unwrap();
    commit_workspace(top);
    git(top, &["sparse-checkout", "set", "--cone", "crates"]);
    let files = git(top, &["ls-files", "-t"]);
    assert!(files.lines().any(|line| line == "S zone/left/data.txt"), "{files}");
    fs::write(top.join("crates/a/tests/value.rs"), "// codechi:test zut\n#[test]\nfn one() { assert_eq!(a::one(), 1); }\n").unwrap();
    git(top, &["add", "-A"]);
}

#[cfg(unix)]
fn shared_workspace(top: &Path, skipped: bool) {
    workspace(top);
    fs::create_dir(top.join("shared")).unwrap();
    fs::write(top.join("shared/helper.rs"), "pub fn expected() -> u8 { 1 }\n").unwrap();
    commit_workspace(top);
    fs::write(top.join("crates/a/tests/value.rs"), "// codechi:test zut\n\
        #[path = \"../../../shared/helper.rs\"] mod helper;\n\
        #[test]\nfn one() { assert_eq!(a::one(), helper::expected()); }\n").unwrap();
    git(top, &["add", "crates/a/tests/value.rs"]);
    if skipped {
        git(top, &["update-index", "--skip-worktree", "shared/helper.rs"]);
    }
}

#[cfg(unix)]
fn nothing_indexed(top: &Path, folder: &str, args: &[&str]) -> std::process::Output {
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let windows = format!(
        "@echo off\r\n\
        if \"%~1\"==\"grep\" if \"%~4\"==\"--in\" if \"%~5\"==\"{}\" goto nothing\r\n\
        \"%~dp0ccting.cmd\" %*\r\n\
        exit /b %ERRORLEVEL%\r\n\
        :nothing\r\n\
        type nul > \"%~dp0asked\"\r\n\
        echo nothing indexed under \"%~5\" 1>&2\r\n\
        exit /b 1\r\n",
        scratch_ting::batch_safe(folder)
    );
    let wrapper = scratch_ting::write_program(&ting.wrapper().with_file_name("placement"), &format!(r#"#!/bin/sh
if [ "$1" = grep ] && [ "$4" = --in ] && [ "$5" = "{folder}" ]; then
    : > "${{0%/*}}/asked"
    printf 'nothing indexed under "%s"\n' "$5" >&2
    exit 1
fi
exec "${{0%/*}}/ccting" "$@"
"#), &windows);
    let out = ting.cjin().current_dir(top).env("CJIN_CCTING", &wrapper).env("CARGO_TARGET_DIR", top.join("target"))
        .args(args).output().unwrap();
    assert!(wrapper.with_file_name("asked").is_file(), "no placement query under {folder}: {out:?}");
    out
}

#[cfg(unix)]
#[test]
fn nothing_indexed_under_shared_stops_only_checked_out_placement() {
    let mut failures = Vec::new();
    for (row, skipped, exit) in [("left out", true, 4), ("checked out", false, 4)] {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path();
        shared_workspace(top, skipped);
        let out = nothing_indexed(top, "shared", &["prove", "--level", "zut", "--json"]);
        let report: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{row}: {e}: {out:?}"));
        let expected = if skipped {
            report["ran"] == 0 && report["fault"]["reason"] == "left-out"
                && report["fault"]["slower_path"] == "prove in a folder that holds it: shared/helper.rs"
                && report["left_out"].as_array().into_iter().flatten().any(|entry| {
                    entry["test"] == "rs:crates/a/test/value::one" && entry["path"] == "shared/helper.rs"
                })
        } else {
            report["refusal"].as_str().is_some_and(|s| s.contains("Ting not ready, nothing run"))
                && report["fault"]["reason"] == "ting-not-ready"
        };
        eprintln!("{row}: {} {report}", out.status);
        if out.status.code() != Some(exit) || report["exit"] != exit || !expected {
            failures.push(format!("{row}: expected exit {exit}, got {} {report}", out.status));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn plan_names_a_left_out_test_under_an_unindexed_folder() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    workspace(top);
    commit_workspace(top);
    let file = "crates/a/tests/value.rs";
    fs::write(top.join(file), "// codechi:test zut\n#[test]\nfn one() { assert_eq!(a::one(), 1); }\n").unwrap();
    git(top, &["add", file]);
    git(top, &["update-index", "--skip-worktree", file]);
    fs::remove_file(top.join(file)).unwrap();
    assert_eq!(git(top, &["ls-files", "-t", file]), "S crates/a/tests/value.rs\n");
    assert!(git(top, &["diff", "--cached", "--name-only", "HEAD"]).lines().any(|line| line == file));
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let out = ting.cjin().current_dir(top).env("CARGO_TARGET_DIR", top.join("target"))
        .args(["prove", "--plan", "--level", "zut", "--json"]).output().unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(out.status.code(), Some(4), "{report}");
    assert_eq!(report["exit"], 4, "{report}");
    assert_eq!(report["fault"]["reason"], "left-out", "{report}");
    assert_eq!(report["ran"], 0, "{report}");
    assert!(report["left_out"].as_array().into_iter().flatten().any(|entry| {
        entry["test"] == file && entry["path"] == file
    }), "{report}");
}

#[cfg(unix)]
#[test]
fn proven_asks_ting_nothing_in_an_unindexed_left_out_folder() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    shared_workspace(top, true);
    fs::remove_file(top.join("shared/helper.rs")).unwrap();
    assert_eq!(git(top, &["ls-files", "-t", "shared/helper.rs"]), "S shared/helper.rs\n");
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    ting.mark();
    let out = ting.cjin().current_dir(top).env("CARGO_TARGET_DIR", top.join("target"))
        .args(["proven", "--level", "zut", "--json"]).output().unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(ting.marker(), None, "{report}");
    assert_eq!(out.status.code(), Some(1), "{report}");
    assert_eq!(report["exit"], 1, "{report}");
    assert!(report["fault"].is_null(), "{report}");
}

#[cfg(unix)]
#[test]
fn prune_asks_ting_nothing_in_an_unindexed_left_out_folder() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    shared_workspace(top, true);
    fs::remove_file(top.join("shared/helper.rs")).unwrap();
    assert_eq!(git(top, &["ls-files", "-t", "shared/helper.rs"]), "S shared/helper.rs\n");
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    ting.mark();
    let out = ting.cjin().current_dir(top).env("CARGO_TARGET_DIR", top.join("target"))
        .args(["prune", "--json"]).output().unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(ting.marker(), None, "{report}");
    assert_eq!(out.status.code(), Some(0), "{report}");
    for key in ["results", "receipts", "outputs"] {
        assert_eq!(report[key], 0, "{key}: {report}");
    }
}

#[cfg(unix)]
#[test]
fn init_places_the_declared_test_past_an_unindexed_left_out_helper() {
    let dir = tempfile::tempdir().unwrap();
    shared_workspace(dir.path(), true);
    let out = nothing_indexed(dir.path(), "shared", &["init"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("jin.toml declares 1 zones"), "{text}");
    assert!(!text.contains("test files declare no level"), "{text}");
}

#[cfg(unix)]
fn swift_workspace(top: &Path, level: &str, assertion: &str) {
    fs::create_dir_all(top.join("one/Tests/CoreTests")).unwrap();
    fs::write(top.join(".gitignore"), ".ccting/\n.build/\n").unwrap();
    fs::write(top.join("jin.toml"), "levels = ['zut', 'zit', 'rit']\n\n[[runner]]\nname = 'test'\nkind = 'swift'\nroots = ['one']\n\n\
        [[zone]]\nname = 'one'\npaths = ['one']\n").unwrap();
    fs::write(top.join("one/Package.swift"), "// swift-tools-version:5.9\nimport PackageDescription\n\
        let package = Package(name: \"Sample\", targets: [.testTarget(name: \"CoreTests\")])\n").unwrap();
    fs::write(top.join("one/Tests/CoreTests/PriceTests.swift"), format!("// codechi:test {level}\nimport XCTest\n\
        final class PriceTests: XCTestCase {{ func testCents() {{ {assertion} }} }}\n")).unwrap();
}

#[cfg(unix)]
fn swift_left_out(top: &Path, level: &str) {
    swift_workspace(top, level, "XCTFail()");
    commit_workspace(top);
    git(top, &["update-index", "--skip-worktree", "one/Tests/CoreTests/PriceTests.swift"]);
}

#[cfg(unix)]
#[test]
fn init_lists_past_the_unindexed_left_out_swift_test_target() {
    let dir = tempfile::tempdir().unwrap();
    swift_left_out(dir.path(), "zut");
    let out = nothing_indexed(dir.path(), "one/Tests/CoreTests", &["init"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("jin.toml declares 1 zones"), "{text}");
    assert!(!text.contains("test files declare no level"), "{text}");
    assert!(!text.contains("Ting not ready") && !stderr.contains("Ting not ready"), "{out:?}");
}

#[cfg(unix)]
#[test]
fn init_names_unlisted_level_in_unindexed_left_out_swift_test_target() {
    let mut failures = Vec::new();
    for (args, undeclared) in [(&["init"][..], false), (&["init", "--undeclared"][..], true)] {
        let dir = tempfile::tempdir().unwrap();
        swift_left_out(dir.path(), "zzz");
        let out = nothing_indexed(dir.path(), "one/Tests/CoreTests", args);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let path = "one/Tests/CoreTests/PriceTests.swift";
        let no_undeclared = if undeclared {
            !stdout.lines().any(|line| line.starts_with(path))
        } else {
            !stdout.contains("test files declare no level")
        };
        if out.status.code() != Some(0) || !stderr.contains(path) || !stderr.contains("zzz")
            || !stderr.contains("zut, zit, rit") || !no_undeclared
        {
            failures.push(format!("{args:?}: {out:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn tests_for_reads_a_deleted_skip_worktree_swift_test_file_from_git() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    swift_workspace(top, "zit", "XCTAssertEqual(1, 1)");
    commit_workspace(top);
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let out = ting.cjin().current_dir(top)
        .args(["prove", "--level", "zit", "--full", "--because", "store the result", "--json"])
        .output().unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(out.status.code(), Some(0), "{report}");
    assert!(report["ran"].as_u64().is_some_and(|ran| ran >= 1), "{report}");
    let source = "one/Tests/CoreTests/PriceTests.swift";
    git(top, &["update-index", "--skip-worktree", source]);
    fs::remove_file(top.join(source)).unwrap();
    let files = git(top, &["ls-files", "-t", source]);
    assert!(files.lines().any(|line| line == "S one/Tests/CoreTests/PriceTests.swift"), "{files}");
    let out = ting.cjin().current_dir(top).args(["tests-for", "one/Package.swift", "--json"]).output().unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(out.status.code(), Some(0), "{report}");
    assert!(report["tests"].as_array().into_iter().flatten().any(|row| {
        row["test"].as_str().is_some_and(|test| test.starts_with("test:one/Tests/CoreTests/PriceTests.swift::"))
            && row["file"] == "one/Package.swift" && row["levels"] == serde_json::json!(["zit"])
    }), "{report}");
}

#[cfg(unix)]
#[test]
fn swift_proof_leaves_out_the_unindexed_test_target_without_a_ting_fallback() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    swift_left_out(top, "zut");
    let out = nothing_indexed(top, "one/Tests/CoreTests", &["prove", "--level", "zut", "--full", "--because", "list the package", "--json"]);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(out.status.code(), Some(4), "{report}");
    assert_eq!(report["exit"], 4, "{report}");
    assert_eq!(report["ran"], 0, "{report}");
    assert_eq!(report["fault"]["reason"], "left-out", "{report}");
    assert!(report["fault"]["slower_path"].as_str().unwrap().contains("one/Tests/CoreTests"), "{report}");
    assert!(!report["findings"].as_array().unwrap().iter().any(|finding| {
        finding.as_str().is_some_and(|line| line.starts_with("Ting not ready"))
    }), "{report}");
}

#[test]
fn cargo_build_listing_a_sparse_folder_reports_left_out_on_both_proofs() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    sparse_repo(top);
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let mut failures = Vec::new();
    for proof in 1..=2 {
        let out = ting.cjin().current_dir(top).env("CARGO_TARGET_DIR", top.join("target"))
            .args(["prove", "--level", "zut", "--json"]).output().unwrap();
        let report: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("proof {proof}: {e}: {out:?}"));
        let matches = report["left_out"].as_array().into_iter().flatten().filter(|entry| {
            entry["path"] == "zone/left" && entry["test"] == "rs:crates/a/test/value::one"
        }).count();
        if out.status.code() != Some(4) || report["exit"] != 4 || report["fault"]["reason"] != "left-out"
            || report["ran"] != 0 || matches != 1 {
            failures.push(format!("proof {proof}: {} {report}", out.status));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn sparse_init_repo(top: &Path) {
    let write = |path: &str, text: &str| {
        let path = top.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write("jin.toml", "levels = ['zut', 'zit', 'rit']\n\n\
        [[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['crates/a']\n\n\
        [[runner]]\nname = 'gone'\nkind = 'cargo'\nroots = ['zone/left']\n\n\
        [[zone]]\nname = 'a'\npaths = ['crates/a']\n");
    write(".gitignore", ".ccting/\ntarget/\n");
    write("Cargo.toml", "[workspace]\nmembers = ['crates/a']\nresolver = '2'\n");
    write("Cargo.lock", "version = 4\n\n[[package]]\nname = \"a\"\nversion = \"0.1.0\"\n");
    write("crates/a/Cargo.toml", "[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n");
    write("crates/a/src/lib.rs", "pub fn one() -> u8 { 1 }\n");
    write("crates/a/tests/value.rs", "// codechi:test zut\n#[test]\nfn one() { assert_eq!(a::one(), 1); }\n");
    write("zone/left/Cargo.toml", "[package]\nname = 'left'\nversion = '0.1.0'\nedition = '2021'\n");
    write("zone/left/Package.swift", "// swift-tools-version:5.9\n");
    write("zone/left/src/lib.rs", "pub fn left() {}\n");
    let git = |args: &[&str]| {
        let out = Command::new("git").current_dir(top).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        out.stdout
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "-A"]);
    git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]);
    git(&["sparse-checkout", "set", "--cone", "crates"]);
    let files = String::from_utf8(git(&["ls-files", "-t"])).unwrap();
    assert!(files.lines().any(|line| line == "S zone/left/Cargo.toml"), "{files}");
}

#[test]
fn prove_names_a_left_out_cargo_root_as_the_left_out_fault() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    sparse_init_repo(top);
    let config = top.join("jin.toml");
    let text = fs::read_to_string(&config).unwrap();
    fs::write(config, text.replace("\npaths = ['crates/a']\n", "\npaths = ['crates/a', 'zone/left']\n")).unwrap();
    fs::write(top.join("crates/a/tests/value.rs"), "// codechi:test zut\n#[test]\nfn one() { assert!(a::one() > 0); }\n").unwrap();
    let staged = Command::new("git").current_dir(top).args(["add", "-A"]).output().unwrap();
    assert!(staged.status.success(), "{staged:?}");
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let prove = |extra: &[&str]| ting.cjin().current_dir(top).env("CARGO_TARGET_DIR", top.join("target"))
        .args(["prove", "--level", "zut"]).args(extra).output().unwrap();
    let json = prove(&["--json"]);
    let text = prove(&[]);
    assert_eq!(String::from_utf8_lossy(&text.stdout).lines().last(),
        Some("tool fault: left-out; slower path: prove in a folder that holds it: gone:zone/left"), "{text:?}");
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(report["fault"]["reason"], "left-out", "{report}");
    assert!(report["fault"]["paths"].as_array().unwrap().iter().any(|path| path == "gone:zone/left"), "{report}");
    assert_eq!(report["ran"], 1, "{report}");
    assert!(report["tests"].as_array().into_iter().flatten().any(|row| {
        row["test"] == "rs:crates/a/test/value::one" && row["answered"] == false && row["outcome"] == "pass"
    }), "{report}");
    assert_eq!(report["exit"], 4);
    assert_eq!(json.status.code(), Some(4));
    assert_eq!(text.status.code(), Some(4));
}

#[test]
fn init_names_each_left_out_root_and_manifest_once_and_exits_0() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    sparse_init_repo(top);
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let mut command = ting.cjin();
    for (var, value) in [("RUSTUP_HOME", option_env!("RUSTUP_HOME")), ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"))] {
        if let Some(value) = value {
            command.env(var, value);
        }
    }
    let out = command.current_dir(top).env("CARGO_TARGET_DIR", top.join("target")).arg("init").output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    for expected in [
        "cjin init: gone:zone/left was not listed: this folder leaves it out; run init in a checkout that holds it to list it",
        "cjin init: zone/left/Cargo.toml is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it",
        "cjin init: zone/left/Package.swift is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it",
    ] {
        assert_eq!(stderr.lines().filter(|line| *line == expected).count(), 1, "{expected}: {stderr}");
    }
    assert!(!stderr.contains("listing-incomplete") && !String::from_utf8_lossy(&out.stdout).contains("listing-incomplete"), "{out:?}");
    let written = fs::read_to_string(top.join("jin.toml")).unwrap();
    assert!(written.contains("[[runner]]\nname = 'gone'\nkind = 'cargo'\nroots = ['zone/left']"), "{written}");
}
