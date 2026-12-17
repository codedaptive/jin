// codechi:test rit
//! `prove --within` and `--jobs` (rulings 48, 50 and 61) on a scratch pytest repository indexed by Ting: zone `z` with two
//! test files, each new.
use std::path::Path;
use std::process::{Command, Output};

fn write(top: &Path, file: &str, text: &str) {
    let path = top.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn ting() -> String {
    std::env::var("CJIN_CCTING").unwrap_or_else(|_| "ccting".into())
}

fn serving() -> bool {
    let out = Command::new(ting()).arg("daemon").output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim_start().starts_with("pid ")
}

fn prove(top: &Path, state: &Path, args: &[&str]) -> (Output, serde_json::Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_cjin")).current_dir(top).env_remove("CJIN_CONFIG").env("CJIN_STATE_DIR", state)
        .args(["prove", "--level", "zut", "--json"]).args(args).output().unwrap();
    let value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    (out, value)
}

/// Ruling 61 (the trial's `--within 150s` on a repository with no stored durations): a file of six tests none of
/// which has a stored duration is launched while time remains, though six times the 30 s limit is more than the bound;
/// Jin does not assume 30 s for each test. With stored durations a bounded call runs again as it should.
#[test]
fn r61_a_first_bounded_proof_with_no_stored_durations_runs_its_tests() {
    let dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let top = dir.path();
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
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let (bounded, first) = prove(top, state.path(), &["--within", "150s"]);
    write(top, "z/test_a.py", &format!("# codechi:test zut\n{six}\n"));
    let synced = Command::new(ting()).arg("sync").arg(top).output().unwrap();
    let (_, known) = prove(top, state.path(), &["--within", "150s", "--jobs", "2"]);
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
    assert!(indexed.status.success(), "{indexed:?}");
    assert_eq!((first["exit"].as_i64(), first["ran"].as_i64()), (Some(0), Some(7)),
        "a first bounded proof with no stored durations did not run its tests: {first}");
    assert!(String::from_utf8_lossy(&bounded.stderr).contains("cjin: size: this proof runs 7 tests, how long they take is not yet known"), "{bounded:?}");
    assert!(synced.status.success(), "{synced:?}");
    assert_eq!((known["exit"].as_i64(), known["ran"].as_i64()), (Some(0), Some(6)), "{known}");
}

/// A Ting that never answers: `prove --within 1s` still ends at the bound, with nothing added to it (ruling 61),
/// naming the call it stopped, instead of waiting for Ting.
#[test]
fn the_bound_holds_through_a_ting_call_that_never_ends() {
    let dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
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
    let out = Command::new(env!("CARGO_BIN_EXE_cjin")).current_dir(top).env_remove("CJIN_CONFIG").env("CJIN_STATE_DIR", state.path())
        .env("CJIN_CCTING", &slow).args(["prove", "--level", "zut", "--json", "--within", "1s"]).output().unwrap();
    let took = started.elapsed();
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert!(took < std::time::Duration::from_secs(20), "prove --within 1s waited {took:?} for Ting: {value}");
    assert_ne!(value["exit"], 0, "{value}");
    assert!(value.to_string().contains("was stopped at the bound --within gave this invocation"), "{value}");
}

/// Ruling 72: under `--within`, the first test file of a call is launched though its stored durations add up to more
/// than the time left, so the call makes progress; a later one that does not fit is held back and the call exits 5.
#[test]
fn r72_the_first_file_is_launched_whatever_it_needs_and_a_later_one_is_held_back() {
    let dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let top = dir.path();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    let slow = |n: usize| format!("# codechi:test zut\nimport time\n{}\n\ndef test_slow():\n    time.sleep(3)\n", "#\n".repeat(n));
    write(top, "z/test_a.py", &slow(0));
    write(top, "z/test_b.py", &slow(0));
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let (_, full) = prove(top, state.path(), &["--full", "--because", "stored durations"]);
    write(top, "z/test_a.py", &slow(1));
    write(top, "z/test_b.py", &slow(1));
    let synced = Command::new(ting()).arg("sync").arg(top).output().unwrap();
    let (_, bounded) = prove(top, state.path(), &["--within", "2s"]);
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
    assert!(indexed.status.success() && synced.status.success(), "{indexed:?} {synced:?}");
    assert_eq!(full["ran"].as_i64(), Some(2), "{full}");
    let findings = bounded["findings"].to_string();
    assert_eq!((bounded["exit"].as_i64(), bounded["ran"].as_i64()), (Some(4), Some(0)), "ruling 88: the bound stops the first: {bounded}");
    assert!(findings.contains("1 test runs were started, but the bound stopped 1 tests"),
        "the first file was not launched, the second was not held back, or the call did not say why it made no progress: {bounded}");
}

/// The bound is in force before the first discovery step: a `cargo metadata` that never ends while the roots of a
/// folder of packages are found is stopped at the bound.
#[test]
fn the_bound_holds_while_the_roots_are_found() {
    let dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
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
    let out = Command::new(env!("CARGO_BIN_EXE_cjin")).current_dir(top).env_remove("CJIN_CONFIG").env("CJIN_STATE_DIR", state.path())
        .env("CARGO", &cargo).args(["prove", "--level", "zut", "--json", "--within", "2s"]).output().unwrap();
    let took = started.elapsed();
    assert!(took < std::time::Duration::from_secs(20), "prove --within 2s waited {took:?} for the roots' discovery: {out:?}");
    assert_ne!(out.status.code(), Some(0), "{out:?}");
}
