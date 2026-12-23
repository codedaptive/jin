// codechi:test rit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use scratch_ting::ScratchTing;
use std::fs;
use std::path::Path;
use std::process::Command;

fn sparse_repo(top: &Path) {
    let write = |path: &str, text: &str| {
        let path = top.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write("jin.toml", "levels = ['zut', 'zit', 'rit']\n\n[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['crates/a']\n\n\
        [[zone]]\nname = 'a'\npaths = ['crates/a']\n");
    write(".gitignore", ".ccting/\ntarget/\n");
    write("zone/left/data.txt", "data");
    write("Cargo.toml", "[workspace]\nmembers = ['crates/a']\nresolver = '2'\n");
    write("Cargo.lock", "version = 4\n\n[[package]]\nname = \"a\"\nversion = \"0.1.0\"\n");
    write("crates/a/Cargo.toml", "[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n");
    write("crates/a/src/lib.rs", "pub fn one() -> u8 { 1 }\n");
    write("crates/a/build.rs", "fn main() {\n    assert!(std::path::Path::new(\"../../jin.toml\").is_file());\n    \
        let _ = std::fs::read_dir(\"../../zone/left\");\n}\n");
    write("crates/a/tests/value.rs", "// codechi:test zut\n#[test]\nfn one() { assert!(a::one() > 0); }\n");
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
    assert!(files.lines().any(|line| line == "S zone/left/data.txt"), "{files}");
    write("crates/a/tests/value.rs", "// codechi:test zut\n#[test]\nfn one() { assert_eq!(a::one(), 1); }\n");
    git(&["add", "-A"]);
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
