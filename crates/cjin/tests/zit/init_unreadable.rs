// codechi:test zit
#![cfg(unix)]

use crate::cjin_under_test::cjin_under_test;
use crate::ready_ting::ready_ting;
use crate::scratch_ting::ScratchTing;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn init_names_unreadable_test_file_with_held_and_stored_tests_once() {
    let repo = tempfile::tempdir().unwrap();
    assert!(Command::new("git").current_dir(repo.path()).args(["init", "-q"]).status().unwrap().success());
    fs::create_dir_all(repo.path().join("sample")).unwrap();
    fs::write(repo.path().join("jin.toml"), format!(
        "levels = [\"zut\", \"zit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"sample\"]\n",
        serde_json::to_string(&crate::interpreter::interpreter()).unwrap()
    )).unwrap();
    fs::write(repo.path().join("sample/lib.py"), "def one(): return 1\n").unwrap();
    let test_file = repo.path().join("sample/test_a.py");
    fs::write(&test_file, "from lib import one\ndef test_one(): assert one() == 1\n").unwrap();
    fs::write(repo.path().join("sample/test_b.py"),
        "from lib import one\ndef test_two(): assert open('sample/test_a.py').read() and one() == 1\n").unwrap();
    assert!(Command::new("git").current_dir(repo.path()).args(["add", "."]).status().unwrap().success());
    assert!(Command::new("git").current_dir(repo.path())
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"])
        .status().unwrap().success());
    let ting = ScratchTing::new();
    ready_ting(&ting);
    let proof = cjin_under_test(&ting.cjin()).current_dir(repo.path())
        .env("CCTING_STATE_DIR", ting.ting_state())
        .args(["prove", "--level", "zut", "--full", "--because", "seed the store"]).output().unwrap();
    assert_eq!(proof.status.code(), Some(0), "{proof:?}");
    for id in ["py:sample/test_a.py::test_one", "py:sample/test_b.py::test_two"] {
        assert!(String::from_utf8_lossy(&proof.stdout).contains(id), "{proof:?}");
    }

    let original_permissions = fs::metadata(&test_file).unwrap().permissions();
    fs::set_permissions(&test_file, fs::Permissions::from_mode(0o000)).unwrap();
    let readable = fs::File::open(&test_file).is_ok();
    if readable {
        fs::set_permissions(&test_file, original_permissions.clone()).unwrap();
    }
    assert!(!readable, "mode 000 does not stop this process reading, so this row cannot reach the unreadable path");
    let out = cjin_under_test(&ting.cjin()).current_dir(repo.path())
        .env("CCTING_STATE_DIR", ting.ting_state()).args(["init", "--undeclared"]).output();
    fs::set_permissions(&test_file, original_permissions).unwrap();
    let out = out.unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<_> = stderr.lines().filter(|line| line.contains("sample/test_a.py") && line.contains("unreadable")).collect();
    assert_eq!(lines.len(), 1, "{out:?}");
    assert_eq!(lines[0], "cjin init: sample/test_a.py is unreadable, so its tests are unknown and none of them run; \
        the tests that depend on it: py:sample/test_a.py::test_one, py:sample/test_b.py::test_two.", "{out:?}");
    for text in ["ERROR collecting", "PermissionError", "Interrupted:", "listing-incomplete"] {
        assert!(!stderr.contains(text), "{out:?}");
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let output_lines = stdout.lines().chain(stderr.lines());
    assert!(output_lines.clone().any(|line| line != lines[0] && line.contains("sample/test_b.py\t# codechi:test ")), "{out:?}");
    assert!(!output_lines.into_iter().any(|line| line.contains("sample/test_a.py\t# codechi:test ")), "{out:?}");
}
