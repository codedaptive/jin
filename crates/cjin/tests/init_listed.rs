// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use scratch_ting::ScratchTing;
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
