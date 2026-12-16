// codechi:test rit
//! `prove --within` and `--jobs` (rulings 48 to 50) on a scratch pytest repository indexed by Ting: zone `z` with two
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

#[test]
fn r49_a_bound_launches_only_what_its_limit_lets_finish_and_without_one_every_test_runs() {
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
    for name in ["a", "b"] {
        write(top, &format!("z/test_{name}.py"), &format!("# codechi:test zut\n\n\ndef test_{name}():\n    assert True\n"));
    }
    assert!(Command::new("git").current_dir(top).args(["add", "-A"]).status().unwrap().success());
    let before = serving();
    let indexed = Command::new(ting()).arg("init").arg(top).output().unwrap();
    let (bounded, short) = prove(top, state.path(), &["--within", "1s"]);
    let (_, full) = prove(top, state.path(), &["--jobs", "2"]);
    write(top, "z/test_a.py", "# codechi:test zut\n\n\ndef test_a():\n    assert 1\n");
    let synced = Command::new(ting()).arg("sync").arg(top).output().unwrap();
    let (_, known) = prove(top, state.path(), &["--within", "20s"]);
    if !before && serving() {
        Command::new(ting()).args(["daemon", "--stop"]).output().unwrap();
    }
    assert!(indexed.status.success(), "{indexed:?}");
    assert_eq!(short["exit"], 4, "{short}");
    assert_eq!(short["ran"], 0, "{short}");
    let findings = short["findings"].to_string();
    assert!(findings.contains("--within 1 s left no time to launch a test"), "{findings}");
    assert!(!findings.contains("repeat: cjin prove"), "{findings}");
    assert!(String::from_utf8_lossy(&bounded.stderr).contains("cjin: size: this proof runs 2 tests"), "{bounded:?}");
    assert_eq!((full["exit"].as_i64(), full["ran"].as_i64()), (Some(0), Some(2)), "{full}");
    assert!(synced.status.success(), "{synced:?}");
    assert_eq!((known["exit"].as_i64(), known["ran"].as_i64()), (Some(4), Some(0)),
        "a stored duration of a few milliseconds let a test whose limit is 30 s start inside a 20 s bound: {known}");
}

/// A Ting that never answers: `prove --within 1s` still ends at its one deadline (the bound and one test's limit),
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
    assert!(took < std::time::Duration::from_secs(60), "prove --within 1s waited {took:?} for Ting: {value}");
    assert_ne!(value["exit"], 0, "{value}");
    assert!(value.to_string().contains("was stopped at the bound --within gave this invocation"), "{value}");
}
