// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/sparse_repo.rs"]
mod sparse_repo;

use scratch_ting::ScratchTing;
use sparse_repo::sparse_repo;
use std::path::Path;
use std::process::Command;

const ZONE_A: &str = "name = \"a\" paths = [\"crates/a\"]";
const ZONE_B: &str = "name = \"b\" paths = [\"crates/b\"]";

fn write(top: &Path, file: &str, text: &str) {
    let path = top.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn package(top: &Path, name: &str) {
    write(top, &format!("crates/{name}/Cargo.toml"), &format!("[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2021'\n"));
    write(top, &format!("crates/{name}/src/lib.rs"), "pub fn one() -> u8 { 1 }\n");
    write(top, &format!("crates/{name}/tests/value.rs"), &format!("// codechi:test zut\n#[test]\nfn one() {{ assert_eq!({name}::one(), 1); }}\n"));
}

fn sparse_of(top: &Path, cone: &str) {
    write(top, ".gitignore", ".ccting/\ntarget/\nCargo.lock\n");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"],
        &["sparse-checkout", "set", "--cone", cone],
    ] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success(), "{args:?}");
    }
}

fn init_drafting(top: &Path, ting: &ScratchTing, runners: &str, manifest: &str, times: usize) -> Vec<String> {
    write(top, "jin.toml", &format!("levels = ['zut', 'zit', 'rit']\n\n{runners}"));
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
    let named = format!("cjin init: {manifest} is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it");
    assert_eq!(out.status.code(), Some(0), "{}: {out:?}", top.display());
    assert_eq!(stderr.lines().filter(|line| *line == named).count(), times, "{}: {stderr}", top.display());
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    written.split("[[zone]]\n").skip(1).map(|t| t.lines().take(2).collect::<Vec<_>>().join(" ")).collect()
}

fn full_and_sparse(sparse: &Path, full: &Path, runners: &str, manifest: &str) -> [Vec<String>; 2] {
    assert!(Command::new("git").arg("clone").arg("-q").arg(sparse).arg(full).status().unwrap().success());
    let ting = ScratchTing::new();
    [init_drafting(full, &ting, runners, manifest, 0), init_drafting(sparse, &ting, runners, manifest, 1)]
}

#[test]
fn a_sparse_init_names_a_left_out_package_it_drafts_no_zone_for_and_drafts_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let sparse = dir.path().join("sparse");
    std::fs::create_dir(&sparse).unwrap();
    sparse_repo(&sparse, &["crates/a", "crates/b"]);
    assert!(!sparse.join("crates/b").exists());
    let runners = "[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['crates/a', 'crates/b']\n";
    let drafted = full_and_sparse(&sparse, &dir.path().join("full"), runners, "crates/b/Cargo.toml");
    assert_eq!(drafted, [vec![ZONE_A, ZONE_B], vec![ZONE_A]]);
}

#[test]
fn a_sparse_init_names_a_left_out_member_of_a_present_workspace_and_drafts_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let sparse = dir.path().join("sparse");
    write(&sparse, "Cargo.toml", "[workspace]\nmembers = ['crates/*']\nresolver = '2'\n");
    package(&sparse, "a");
    package(&sparse, "b");
    sparse_of(&sparse, "crates/a");
    assert!(!sparse.join("crates/b").exists());
    let runners = "[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['.']\n";
    let drafted = full_and_sparse(&sparse, &dir.path().join("full"), runners, "crates/b/Cargo.toml");
    assert_eq!(drafted, [vec![ZONE_A, ZONE_B], vec![ZONE_A]]);
}

#[test]
fn a_sparse_init_names_a_left_out_swift_root() {
    let dir = tempfile::tempdir().unwrap();
    let sparse = dir.path().join("sparse");
    write(&sparse, "Cargo.toml", "[workspace]\nmembers = ['crates/a']\nresolver = '2'\n");
    package(&sparse, "a");
    write(&sparse, "apps/ios/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(name: \"Ios\", targets: [.target(name: \"Ios\")])\n");
    write(&sparse, "apps/ios/Sources/Ios/Ios.swift", "public func one() -> Int { 1 }\n");
    sparse_of(&sparse, "crates/a");
    assert!(!sparse.join("apps/ios").exists());
    let runners = "[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['.']\n\n[[runner]]\nname = 'sw'\nkind = 'swift'\nroots = ['apps/ios']\n";
    let drafted = init_drafting(&sparse, &ScratchTing::new(), runners, "apps/ios/Package.swift", 1);
    assert_eq!(drafted, [ZONE_A]);
}
