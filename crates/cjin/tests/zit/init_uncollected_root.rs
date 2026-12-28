// codechi:test zit
#![cfg(unix)]

use crate::cjin_under_test::cjin_under_test;
use crate::ready_ting::ready_ting;
use crate::scratch_ting::ScratchTing;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn init_names_readable_uncollected_file_and_unreadable_file_and_lists_root() {
    let repo = tempfile::tempdir().unwrap();
    assert!(Command::new("git").current_dir(repo.path()).args(["init", "-q"]).status().unwrap().success());
    fs::create_dir_all(repo.path().join("sample")).unwrap();
    fs::write(repo.path().join("jin.toml"), format!(
        "levels = [\"zut\", \"zit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"sample\"]\n",
        serde_json::to_string(&crate::interpreter::interpreter()).unwrap()
    )).unwrap();
    fs::write(repo.path().join("sample/test_broken.py"), "import no_such_module_xyz\ndef test_never(): pass\n").unwrap();
    let test_file = repo.path().join("sample/test_a.py");
    fs::write(&test_file, "def test_one(): assert 1 == 1\n").unwrap();
    fs::write(repo.path().join("sample/test_b.py"), "def test_two(): assert 1 + 1 == 2\n").unwrap();
    assert!(Command::new("git").current_dir(repo.path()).args(["add", "."]).status().unwrap().success());
    assert!(Command::new("git").current_dir(repo.path())
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"])
        .status().unwrap().success());
    let ting = ScratchTing::new();
    ready_ting(&ting);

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
    assert_eq!(stderr.lines().filter(|line| line.starts_with("finding: ") && line.contains("could not collect sample/test_broken.py")).count(), 1, "{out:?}");
    assert!(stderr.contains("no_such_module_xyz"), "{out:?}");
    assert_eq!(stderr.lines().filter(|line| line.starts_with("finding: ") && line.contains("sample/test_a.py") && line.contains("unreadable")).count(), 1, "{out:?}");
    assert!(!stderr.lines().any(|line| line.contains("could not collect sample/test_a.py")), "{out:?}");
    assert!(!stderr.contains("listing-incomplete"), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.lines().chain(stderr.lines()).any(|line| line.contains("sample/test_b.py\t# codechi:test ")), "{out:?}");
}
