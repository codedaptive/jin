// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/sparse_repo.rs"]
mod sparse_repo;

use scratch_ting::ScratchTing;
use sparse_repo::sparse_repo;
use std::path::Path;
use std::process::{Command, Output};

fn write(top: &Path, file: &str, text: &str) {
    let path = top.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn index(top: &Path, ting: &ScratchTing) {
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
}

fn cjin(top: &Path, ting: &ScratchTing, verb: &str) -> Output {
    let mut command = ting.cjin();
    for (var, value) in [("RUSTUP_HOME", option_env!("RUSTUP_HOME")), ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"))] {
        if let Some(value) = value {
            command.env(var, value);
        }
    }
    command.current_dir(top).env("CARGO_TARGET_DIR", top.join("target")).arg(verb).output().unwrap()
}

fn text(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

#[test]
fn a_test_build_that_fails_stops_init_with_its_errors_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "Cargo.toml", "[package]\nname = \"one\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "src/lib.rs", "pub fn one() -> i32 { 1 }\n");
    write(top, "tests/broken.rs", "#[test]\nfn broken() {\n    let x: i32 = \"text\";\n}\n");
    write(top, ".gitignore", ".ccting/\ntarget/\n");
    index(top, &ting);

    let out = cjin(top, &ting, "init");
    let report = text(&out);
    assert_eq!(out.status.code(), Some(1), "{report}");
    assert!(report.contains("mismatched types"), "{report}");
    assert!(!report.contains("tool fault:"), "{report}");
    assert!(!top.join("jin.toml").exists(), "{report}");
}

#[test]
fn a_missing_test_tool_ends_init_on_tool_missing_and_keeps_no_listing() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = \"/nonexistent/python3\"\nroots = [\"tests\"]\n\n[[zone]]\nname = \"shop\"\npaths = [\"shop\", \"tests\"]\n";
    write(top, "shop/__init__.py", "");
    write(top, "shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    write(top, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    write(top, "jin.toml", config);
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    index(top, &ting);

    let out = cjin(top, &ting, "init");
    let report = text(&out);
    assert_eq!(out.status.code(), Some(4), "{report}");
    assert!(report.lines().filter(|line| !line.trim().is_empty()).last().is_some_and(|line| line.starts_with("tool fault: tool-missing;")), "{report}");
    assert!(report.contains("not installed"), "{report}");
    assert_eq!(std::fs::read(top.join("jin.toml")).unwrap(), config.as_bytes(), "{report}");
    let shown = text(&cjin(top, &ting, "show"));
    assert!(!shown.lines().any(|line| line.contains("listing: the tests of py:tests")), "{shown}");
}

#[test]
fn a_sparse_init_names_a_left_out_root_once_and_keeps_it_in_jin_toml() {
    let dir = tempfile::tempdir().unwrap();
    let sparse = dir.path().join("sparse");
    let full = dir.path().join("full");
    std::fs::create_dir(&sparse).unwrap();
    sparse_repo(&sparse, &["crates/a", "crates/b"]);
    assert!(!sparse.join("crates/b").exists());
    assert!(Command::new("git").arg("clone").arg("-q").arg(&sparse).arg(&full).status().unwrap().success());
    assert!(full.join("crates/b/Cargo.toml").is_file());
    let ting = ScratchTing::new();
    let named = "rs:crates/b was not listed: this folder leaves it out; run init in a checkout that holds it to list it";
    let mut roots = Vec::new();
    for (top, times) in [(&full, 0), (&sparse, 1)] {
        write(top, "jin.toml", "levels = ['zut', 'zit', 'rit']\n\n[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['crates/a', 'crates/b']\n");
        let indexed = ting.ting().arg("init").arg(top).output().unwrap();
        assert!(indexed.status.success(), "{indexed:?}");
        let out = cjin(top, &ting, "init");
        let report = text(&out);
        assert_eq!(out.status.code(), Some(0), "{}: {report}", top.display());
        for fault in ["tool fault", "listing-incomplete", "no package", "no Cargo package"] {
            assert!(!report.contains(fault), "{fault}: {report}");
        }
        assert_eq!(report.lines().filter(|line| line.contains(named)).count(), times, "{report}");
        let written = std::fs::read_to_string(top.join("jin.toml")).unwrap();
        assert!(written.contains("[[zone]]"), "{written}");
        roots.push(written.lines().filter(|line| line.starts_with("roots")).map(str::to_owned).collect::<Vec<_>>());
    }
    assert_eq!(roots[1], ["roots = ['crates/a', 'crates/b']"]);
    assert_eq!(roots[0], roots[1]);
}

const ZONE_A: &str = "name = \"a\" paths = [\"crates/a\"]";
const ZONE_B: &str = "name = \"b\" paths = [\"crates/b\"]";

fn cannot_tell(path: &str) -> String {
    format!("cjin init: {path} is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it")
}

fn package(top: &Path, name: &str) {
    write(top, &format!("crates/{name}/Cargo.toml"), &format!("[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2021'\n"));
    write(top, &format!("crates/{name}/src/lib.rs"), "pub fn one() -> u8 { 1 }\n");
    write(top, &format!("crates/{name}/tests/value.rs"), &format!("// codechi:test zut\n#[test]\nfn one() {{ assert_eq!({name}::one(), 1); }}\n"));
}

fn sparse_of(top: &Path, cone: &str) {
    write(top, ".gitignore", ".ccting/\ntarget/\nCargo.lock\n");
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"],
        &["sparse-checkout", "set", "--cone", cone]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success(), "{args:?}");
    }
}

fn init_drafting(top: &Path, ting: &ScratchTing, runners: &str, named: &str, times: usize) -> Vec<String> {
    write(top, "jin.toml", &format!("levels = ['zut', 'zit', 'rit']\n\n{runners}"));
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let out = cjin(top, ting, "init");
    let report = text(&out);
    assert_eq!(out.status.code(), Some(0), "{}: {report}", top.display());
    assert_eq!(report.lines().filter(|line| line.contains(named)).count(), times, "{}: {report}", top.display());
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    written.split("[[zone]]\n").skip(1).map(|t| t.lines().take(2).collect::<Vec<_>>().join(" ")).collect()
}

fn full_and_sparse(sparse: &Path, full: &Path, runners: &str, named: &str) -> [Vec<String>; 2] {
    assert!(Command::new("git").arg("clone").arg("-q").arg(sparse).arg(full).status().unwrap().success());
    let ting = ScratchTing::new();
    [init_drafting(full, &ting, runners, named, 0), init_drafting(sparse, &ting, runners, named, 1)]
}

#[test]
fn a_sparse_init_names_a_left_out_package_it_drafts_no_zone_for_and_drafts_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let sparse = dir.path().join("sparse");
    std::fs::create_dir(&sparse).unwrap();
    sparse_repo(&sparse, &["crates/a", "crates/b"]);
    let runners = "[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['crates/a', 'crates/b']\n";
    let drafted = full_and_sparse(&sparse, &dir.path().join("full"), runners, &cannot_tell("crates/b"));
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
    let drafted = full_and_sparse(&sparse, &dir.path().join("full"), runners, &cannot_tell("crates/b"));
    assert_eq!(drafted, [vec![ZONE_A, ZONE_B], vec![ZONE_A]]);
}

#[test]
fn a_sparse_init_names_a_left_out_swift_root() {
    let dir = tempfile::tempdir().unwrap();
    let sparse = dir.path().join("sparse");
    write(&sparse, "Cargo.toml", "[workspace]\nmembers = ['crates/a']\nresolver = '2'\n");
    package(&sparse, "a");
    write(&sparse, "apps/ios/Package.swift", "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(name: \"Ios\", \
        targets: [.target(name: \"Ios\")])\n");
    write(&sparse, "apps/ios/Sources/Ios/Ios.swift", "public func one() -> Int { 1 }\n");
    sparse_of(&sparse, "crates/a");
    assert!(!sparse.join("apps/ios").exists());
    let runners = "[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['.']\n\n[[runner]]\nname = 'sw'\nkind = 'swift'\nroots = ['apps/ios']\n";
    let drafted = init_drafting(&sparse, &ScratchTing::new(), runners, &cannot_tell("apps/ios"), 1);
    assert_eq!(drafted, [ZONE_A]);
}
