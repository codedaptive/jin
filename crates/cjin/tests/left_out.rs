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
    write("jin.toml", "levels = ['zut', 'zit', 'rit']\n\n[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['crates']\n\n\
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
fn cargo_build_listing_a_sparse_folder_gives_no_result_on_either_proof() {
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
        eprintln!("proof {proof}: {} {report}", out.status);
        if !out.status.success() || report["exit"] != 0 || report["ran"] != 0 || matches != 1 {
            failures.push(format!("proof {proof}: {} {report}", out.status));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
