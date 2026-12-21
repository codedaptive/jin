// codechi:test zit
#![cfg(unix)]

#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use ccsrv_db::OpenMode;
use cjin_store::{Observations, SavedRun};
use scratch_ting::ScratchTing;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn a_saving_prove_removes_a_result_past_the_five_newest_codes_and_keeps_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    fs::create_dir(top.join("z")).unwrap();
    fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n").unwrap();
    fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n.pytest_cache/\n").unwrap();
    fs::write(top.join("z/__init__.py"), "").unwrap();
    fs::write(top.join("z/test_pass.py"), "# codechi:test zut\ndef test_pass():\n    assert True\n").unwrap();
    let fake = ting.wrapper().with_file_name("ccting-fake");
    fs::write(&fake, "#!/bin/sh\ncase \"$1\" in\n  --version) echo '1.0.1 (fixture)' ;;\n  tests) echo '{\"tests\":[]}' ;;\n  affected) cat >/dev/null; echo '{\"affectedTests\":[],\"testLevels\":{},\"uncertainTests\":[],\"completeness\":{\"complete\":true,\"reasons\":[]},\"staleFiles\":[]}' ;;\n  *) exit 2 ;;\nesac\n").unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o700)).unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "code"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let test = "py:z/test_pass.py::test_pass";
    let repo = cjin_repo_git::open_repo(top).unwrap();
    let store = cjin_store_db::open_store(&ting.jin_state(), &repo.id, OpenMode::Write).unwrap();
    let mut ids: Vec<String> = ["k1", "k2", "k3", "k4", "k5"].iter().map(|key| store.save_run(&SavedRun {
        test, key, rows: &[], duration_ms: 1, platform: "p", outcome: "pass", output: "", caller: "test", group: None,
    }).unwrap()).collect();
    drop(store);

    let out = ting.cjin().current_dir(top).env("CJIN_CCTING", &fake).env("CCTING_STATE_DIR", ting.ting_state())
        .args(["prove", "--level", "zut", "--full", "--because", "test pruning", "--json"]).output().unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!((out.status.code(), report["ran"].as_i64()), (Some(0), Some(1)), "{report}\nstderr: {}", String::from_utf8_lossy(&out.stderr));

    let store = cjin_store_db::open_store(&ting.jin_state(), &repo.id, OpenMode::Write).unwrap();
    let observations = store.observations_of(&[test.to_string()]).unwrap();
    let fresh: Vec<_> = observations.values().flatten().filter(|observation| !ids.contains(&observation.id)).collect();
    assert_eq!(fresh.len(), 1, "{observations:?}");
    ids.push(fresh[0].id.clone());
    for (index, kept) in [(0, false), (1, true), (2, true), (3, true), (4, true), (5, true)] {
        assert_eq!(store.observation_of(&ids[index]).unwrap().is_some(), kept, "result {}", index + 1);
    }
}
