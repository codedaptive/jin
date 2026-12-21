// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use scratch_ting::ScratchTing;
use std::{fs, path::Path, process::Command};

fn write(top: &Path, file: &str, text: &str) {
    let path = top.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn git(top: &Path, args: &[&str]) -> String {
    let out = Command::new("git").current_dir(top)
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.invalid"])
        .args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn prove_shares_test_builds_between_folders_at_the_resolved_base() {
    let mut missing_second = Vec::new();
    let mut missing_first = Vec::new();
    for kind in ["cargo", "swift"] {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path().canonicalize().unwrap();
        let first = top.join("first");
        let second = top.join("second");
        fs::create_dir(&first).unwrap();
        let ting = ScratchTing::new();
        write(&first, "jin.toml", &format!("levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"test\"\nkind = \"{kind}\"\nroots = [\"packages/one\"]\n\n[[zone]]\nname = \"one\"\npaths = [\"packages/one\"]\n"));
        write(&first, ".gitignore", "/target/\n/.ccting/\n.build/\n");
        let changed = if kind == "cargo" {
            let bin = Path::new(env!("CARGO")).parent().unwrap();
            write(&first, ".cargo/config.toml", &format!("[net]\noffline=true\n[build]\nrustc='{}'\nrustdoc='{}'\nrustc-wrapper='/usr/bin/false'\njobs=1\n[profile.test]\ndebug=0\nincremental=false\n", bin.join("rustc").display(), bin.join("rustdoc").display()));
            write(&first, "Cargo.toml", "[workspace]\nmembers=['packages/one','packages/two']\nresolver='2'\n");
            for name in ["one", "two"] {
                write(&first, &format!("packages/{name}/Cargo.toml"), &format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2021'\n"));
                write(&first, &format!("packages/{name}/src/lib.rs"), "// codechi:test zut\npub fn value() -> u32 { 1 }\n#[test] fn works() { assert_eq!(value(), 1); }\n");
            }
            "packages/one/src/lib.rs"
        } else {
            write(&first, "packages/one/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\nlet package = Package(name: \"Sample\", targets: [.testTarget(name: \"CoreTests\")])\n");
            write(&first, "packages/one/Tests/CoreTests/PriceTests.swift", "// codechi:test zut\nimport XCTest\nfinal class PriceTests: XCTestCase { func testCents() { XCTAssertEqual(1, 1) } }\n");
            "packages/one/Tests/CoreTests/PriceTests.swift"
        };
        git(&first, &["init", "-q", "-b", "main"]);
        git(&first, &["add", "-A"]);
        git(&first, &["commit", "-qm", "base"]);
        let base = git(&first, &["rev-parse", "HEAD"]);
        let source = fs::read_to_string(first.join(changed)).unwrap();
        write(&first, changed, &source.replace('1', "2"));
        git(&first, &["add", "-A"]);
        git(&first, &["commit", "-qm", "change"]);
        let head = git(&first, &["rev-parse", "HEAD"]);
        git(&first, &["worktree", "add", "--detach", second.to_str().unwrap(), &head]);
        write(&second, changed, &source.replace('1', "3"));
        git(&second, &["add", "-A"]);
        git(&second, &["commit", "-qm", "second"]);
        let mut outputs = Vec::new();
        for folder in [&first, &second] {
            let out = ting.cjin().current_dir(folder).env("CARGO", env!("CARGO"))
                .args(["prove", "--level", "zut", "--base", &base]).output().unwrap();
            let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert_eq!(out.status.code(), Some(0), "{kind}, {}: {said}", folder.display());
            outputs.push(said);
        }
        let (empty, filled) = if kind == "cargo" {
            (format!("cargo: this build started from no Cargo build cache (base {base})."),
             format!("cargo: this build started from the Cargo build cache of commit {base} (base {base})."))
        } else {
            (format!("swift: the test build of packages/one had no cache to start from at base {base}."),
             format!("swift: the test build of packages/one started from the cache of commit {base}."))
        };
        if outputs[1].matches(&filled).count() != 1 {
            missing_second.push(format!("{kind}: expected {filled}\n{}", outputs[1]));
        }
        if outputs[0].matches(&empty).count() != 1 {
            missing_first.push(format!("{kind}: expected {empty}\n{}", outputs[0]));
        }
    }
    assert!(missing_second.is_empty(), "second folder did not start from the base cache:\n{}", missing_second.join("\n"));
    assert!(missing_first.is_empty(), "first folder did not report an empty base cache:\n{}", missing_first.join("\n"));
}
