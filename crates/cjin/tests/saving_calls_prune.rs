// codechi:test zit
#![cfg(unix)]

#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "support/write.rs"]
mod write;
#[path = "json/fixture.rs"]
#[allow(dead_code)]
mod fixture;
#[path = "json/fixture_store.rs"]
mod fixture_store;
#[path = "json/throwaway_repo.rs"]
mod throwaway_repo;
#[path = "support/commit_all.rs"]
mod commit_all;
#[path = "support/init_command.rs"]
mod init_command;
#[path = "support/forget_repo.rs"]
mod forget_repo;
#[path = "support/seed.rs"]
mod seed;
#[path = "support/forget_command.rs"]
mod forget_command;
#[path = "support/forget.rs"]
mod forget;

use cjin_store::Observations;
use commit_all::commit_all;
use forget::forget;
use forget_repo::forget_repo;
use init_command::init_command;
use scratch_ting::ScratchTing;
use seed::seed;
use write::write;

#[test]
fn forget_prunes_other_tests_after_clearing_an_error() {
    let (fixture, repo, id) = forget_repo();
    seed(&fixture, &id, "p:error", &[("k", "error")], "");
    for key in ["k1", "k2", "k3"] {
        seed(&fixture, &id, "p:other", &[(key, "pass")], "");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let out = forget(&fixture, repo.path(), "p:error");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let db = fixture.store(&id);
    assert!(db.observations_of(&["p:error".into()]).unwrap().is_empty());
    let left = db.observations_of(&["p:other".into()]).unwrap();
    let mut keys = left.keys().map(|(_, key)| key.as_str()).collect::<Vec<_>>();
    keys.sort_unstable();
    assert_eq!(keys, ["k2", "k3"]);
}

#[test]
fn init_prunes_after_saving_a_pytest_listing() {
    use cjin_store::SavedRun;
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let state = tempfile::tempdir().unwrap();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['tests']\n");
    write(top, "tests/test_one.py", "# codechi:test zut\ndef test_one():\n    assert True\n");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n.pytest_cache/\n");
    commit_all(top);
    assert!(ting.call("init", top).status.success());
    let repo = cjin_repo_git::open_repo(top).unwrap();
    let name = cjin_store_db::repo_folder_name(&repo.id, cfg!(windows));
    let db = cjin_store_db::open_store(state.path(), name, &repo.id, ccsrv_db::OpenMode::Write).unwrap();
    let test = "py:tests/test_one.py::test_one";
    let ids = ["k1", "k2", "k3"].map(|key| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        db.save_run(&SavedRun {
            test, key, rows: &[], duration_ms: 1, platform: "p", outcome: "pass", reason: None, output: "", caller: "test", group: None,
        }).unwrap()
    });
    drop(db);
    let out = init_command(top, &ting).env("CJIN_STATE_DIR", state.path()).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let db = cjin_store_db::open_store(state.path(), name, &repo.id, ccsrv_db::OpenMode::ReadOnly).unwrap();
    assert_eq!(ids.map(|id| db.observation_of(&id).unwrap().is_some()), [false, true, true]);
}
