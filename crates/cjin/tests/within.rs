// codechi:test rit
//! `prove --within` and `--jobs` (rulings 48, 50 and 61) on a scratch pytest repository indexed by Ting: zone `z` with two
//! test files, each new.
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

fn prove(top: &Path, ting: &ScratchTing, args: &[&str]) -> (Output, serde_json::Value) {
    let out = ting.cjin().current_dir(top)
        .args(["prove", "--level", "zut", "--json"]).args(args).output().unwrap();
    let value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    (out, value)
}

#[test]
fn r61_a_first_bounded_proof_with_no_stored_durations_runs_its_tests() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let six: String = (0..6).map(|n| format!("\n\ndef test_{n}():\n    assert True\n")).collect();
    write(top, "z/test_a.py", &format!("# codechi:test zut\n{six}"));
    write(top, "z/test_b.py", "# codechi:test zut\n\n\ndef test_b():\n    assert True\n");
    assert!(Command::new("git").current_dir(top).args(["add", "-A"]).status().unwrap().success());
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let (bounded, first) = prove(top, &ting, &["--within", "150s"]);
    write(top, "z/test_a.py", &format!("# codechi:test zut\n{six}\n"));
    let synced = ting.ting().arg("sync").arg(top).output().unwrap();
    let (_, known) = prove(top, &ting, &["--within", "150s", "--jobs", "2"]);
    assert!(indexed.status.success(), "{indexed:?}");
    assert_eq!((first["exit"].as_i64(), first["ran"].as_i64()), (Some(0), Some(7)),
        "a first bounded proof with no stored durations did not run its tests: {first}");
    assert!(String::from_utf8_lossy(&bounded.stderr).contains("cjin: size: this proof runs 7 tests, how long they take is not yet known"), "{bounded:?}");
    assert!(synced.status.success(), "{synced:?}");
    assert_eq!((known["exit"].as_i64(), known["ran"].as_i64()), (Some(0), Some(6)), "{known}");
}

#[cfg(unix)]
#[test]
fn the_bound_holds_through_a_ting_call_that_never_ends() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    write(top, "z/test_a.py", "# codechi:test zut\n\n\ndef test_a():\n    assert True\n");
    let slow = tools.path().join("ccting");
    std::fs::write(&slow, "#!/bin/sh\nexec sleep 200\n").unwrap();
    std::fs::set_permissions(&slow, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let started = std::time::Instant::now();
    let out = ting.cjin().current_dir(top)
        .env("CJIN_CCTING", &slow).args(["prove", "--level", "zut", "--json", "--within", "1s"]).output().unwrap();
    let took = started.elapsed();
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert!(took < std::time::Duration::from_secs(20), "prove --within 1s waited {took:?} for Ting: {value}");
    assert_eq!(value["exit"], 4, "{value}");
    assert!(value.to_string().contains("was stopped at the bound --within gave this invocation"), "{value}");
    assert!(value.to_string().contains("0 test runs started"), "{value}");
}

#[test]
fn r72_the_first_file_is_launched_whatever_it_needs_and_a_later_one_is_held_back() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    let slow = |seconds: u32| format!("# codechi:test zut\nimport time\n\n\ndef test_slow():\n    time.sleep({seconds})\n");
    write(top, "z/test_a.py", &slow(21));
    write(top, "z/test_b.py", &slow(21));
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let (_, full) = prove(top, &ting, &["--full", "--because", "stored durations", "--jobs", "2"]);
    write(top, "z/test_a.py", &slow(120));
    write(top, "z/test_b.py", &slow(120));
    let synced = ting.ting().arg("sync").arg(top).output().unwrap();
    let (_, bounded) = prove(top, &ting, &["--within", "20s"]);
    assert!(indexed.status.success() && synced.status.success(), "{indexed:?} {synced:?}");
    assert_eq!(full["ran"].as_i64(), Some(2), "{full}");
    let findings = bounded["refusal"].to_string();
    assert_eq!((bounded["exit"].as_i64(), bounded["ran"].as_i64()), (Some(4), Some(0)), "ruling 88: the bound stops the first: {bounded}");
    assert!(findings.contains("1 test runs were started, but the bound stopped 1 tests"),
        "the first file was not launched, the second was not held back, or the call did not say why it made no progress: {bounded}");
}

#[cfg(unix)]
#[test]
fn the_bound_holds_while_the_roots_are_found() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates\"]\n");
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\"]\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "crates/a/src/lib.rs", "");
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let cargo = tools.path().join("cargo");
    std::fs::write(&cargo, "#!/bin/sh\nexec sleep 60\n").unwrap();
    std::fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let started = std::time::Instant::now();
    let out = ting.cjin().current_dir(top)
        .env("CARGO", &cargo).args(["prove", "--level", "zut", "--json", "--within", "2s"]).output().unwrap();
    let took = started.elapsed();
    assert!(took < std::time::Duration::from_secs(20), "prove --within 2s waited {took:?} for the roots' discovery: {out:?}");
    assert_ne!(out.status.code(), Some(0), "{out:?}");
}
