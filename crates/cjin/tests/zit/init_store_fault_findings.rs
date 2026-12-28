// codechi:test zit
use crate::cjin_under_test::cjin_under_test;
use crate::ready_ting::ready_ting;
use crate::scratch_ting::ScratchTing;
use std::{fs, process::Command};

#[test]
fn init_keeps_uncollected_finding_when_listing_store_write_fails() {
    let repo = tempfile::tempdir().unwrap();
    assert!(Command::new("git").current_dir(repo.path()).args(["init", "-q"]).status().unwrap().success());
    fs::create_dir_all(repo.path().join("sample")).unwrap();
    fs::write(repo.path().join("jin.toml"), format!(
        "levels = [\"zut\", \"zit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"sample\"]\n",
        serde_json::to_string(&crate::interpreter::interpreter()).unwrap()
    )).unwrap();
    fs::write(repo.path().join("sample/test_broken.py"), "import no_such_module_xyz\ndef test_never(): pass\n").unwrap();
    fs::write(repo.path().join("sample/test_good.py"), "def test_good(): pass\n").unwrap();
    assert!(Command::new("git").current_dir(repo.path()).args(["add", "."]).status().unwrap().success());
    assert!(Command::new("git").current_dir(repo.path())
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"])
        .status().unwrap().success());
    let ting = ScratchTing::new();
    ready_ting(&ting);
    let id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
    let name = cjin_store_db::repo_folder_name(&id, cfg!(windows));
    let state = ting.jin_state();
    drop(cjin_store_db::open_store(&state, name, &id, ccsrv_db::OpenMode::Write).unwrap());
    let conn = rusqlite::Connection::open(cjin_store_db::store_path(&state, name)).unwrap();
    conn.execute("CREATE TRIGGER refuse_listing BEFORE INSERT ON findings BEGIN SELECT RAISE(ABORT, 'listing write refused'); END;", []).unwrap();
    drop(conn);
    let out = cjin_under_test(&ting.cjin()).current_dir(repo.path())
        .env("CCTING_STATE_DIR", ting.ting_state()).args(["init", "--undeclared"]).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    assert!(stderr.contains("listing write refused"), "{out:?}");
    assert_eq!(stderr.lines().filter(|line| line.starts_with("finding: ") && line.contains("could not collect sample/test_broken.py")).count(), 1, "{out:?}");
}
