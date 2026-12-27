// codechi:test zit
#![cfg(unix)]

use crate::interpreter::interpreter;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn a_pytest_test_that_starts_an_interpreter_says_its_inputs_are_not_known() {
    let repo = tempfile::tempdir().unwrap();
    let top = repo.path();
    let state = tempfile::tempdir().unwrap();
    fs::create_dir(state.path().join("home")).unwrap();
    fs::create_dir(state.path().join("ting")).unwrap();
    fs::create_dir(top.join("z")).unwrap();
    fs::write(top.join("jin.toml"), format!(
        "levels = [\"zut\", \"zit\", \"rit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n", serde_json::to_string(&interpreter()).unwrap()
    )).unwrap();
    fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n.pytest_cache/\n").unwrap();
    fs::write(top.join("z/__init__.py"), "").unwrap();
    fs::write(top.join("z/test_a.py"), "# codechi:test zut\nimport subprocess, sys\ndef test_a():\n    subprocess.run([sys.executable, '-c', 'pass'], check=True)\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let ting = state.path().join("ccting");
    fs::write(&ting, r##"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  status) echo '{"initialized":true,"projectPath":"'"$3"'","version":"1.0.1","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}' ;;
  tests) echo '{"tests":[{"path":"z/test_a.py","level":"zut"}]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":["z/test_a.py"],"testLevels":{"z/test_a.py":"zut"},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"##).unwrap();
    fs::set_permissions(&ting, fs::Permissions::from_mode(0o700)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cjin"))
        .current_dir(top).env_remove("CJIN_CONFIG")
        .env("CJIN_STATE_DIR", state.path()).env("HOME", state.path().join("home"))
        .env("CCTING_STATE_DIR", state.path().join("ting")).env("CJIN_CCTING", &ting)
        .args(["prove", "--level", "zut", "--full", "--because", "x", "--json"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "stdout={stdout}\nstderr={stderr}");
    let report: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|error| panic!("{error}: stdout={stdout}\nstderr={stderr}"));
    assert_eq!(report["ran"], 1, "{report}");
    let suffix = " (inputs not known): results cover every tracked file for py:z/test_a.py::test_a. To widen only the test that starts it, set [feedback] per_case = [\"z/test_a.py\"].";
    assert!(report["findings"].as_array().is_some_and(|findings| findings.iter()
        .filter_map(serde_json::Value::as_str)
        .any(|line| line.strip_suffix(suffix).is_some_and(|image| {
            let install = fs::canonicalize(interpreter()).ok().and_then(|path| path.parent().and_then(|bin| bin.parent()).map(|root| root.to_path_buf()));
            install.is_some_and(|root| fs::canonicalize(image).is_ok_and(|path| path.is_file() && path.starts_with(root)))
        }))), "{report}");
}
