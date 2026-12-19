// codechi:test rit
use super::forget::{doc_test_repo, GOVERNOR};
use super::*;
use cjin_store::{Observations, SavedRun};

#[test]
fn show_answers_with_the_output_of_a_result_id_prove_printed() {
    use cjin_repo::Repository;
    use cjin_rows::{blob_id, group_row, Row, NODE, WT};
    use std::fs;

    let (fixture, repo, id) = doc_test_repo();
    let governor = format!("{GOVERNOR}\n");
    fs::write(repo.path().join("a/src/governor.rs"), &governor).unwrap();
    let test = "rs:a/doc/lib::src/governor.rs - governor::Governor (line 13)";
    let output = "---- src/governor.rs - governor::Governor (line 13) stdout ----\nassertion `left == right` failed\n  left: 1\n right: 2\n";
    let members = [Row::new(WT, "a/src/governor.rs", blob_id(governor.as_bytes())), Row::new(WT, "b/src.rs", blob_id(b"source"))];
    let group = group_row("cargo:a/doc/lib", &members);
    let zone_hash = cjin_repo_git::Git.file_states(repo.path()).unwrap().code_hash(&["a".into()]);
    let rows = [group.clone(), Row::new(WT, "b/notes.txt", blob_id(b"before")), Row::new(NODE, "zone:a", zone_hash)];
    let db = cjin_store_db::open_store(&fixture.0, &id, ccsrv_db::OpenMode::Write).unwrap();
    db.save_run(&SavedRun {
        test, key: "cargo-v3:k", rows: &rows, duration_ms: 1, platform: "p", outcome: "fail", output,
        caller: "test", group: Some(("cargo:a/doc/lib", &group.hash, &members)),
    }).unwrap();
    drop(db);
    fs::write(repo.path().join("b/notes.txt"), "after").unwrap();

    let out = fake_command(&fixture).current_dir(repo.path()).env("CARGO_NET_OFFLINE", "true")
        .args(["prove", "--level", "zut", "--zone", "a", "--json"]).output().unwrap();
    let proved: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    let row = proved["tests"].as_array().unwrap().iter()
        .find(|row| row["test"] == test && row["answered"] == true && row["outcome"] == "fail")
        .unwrap_or_else(|| panic!("{proved}"));
    let result = row["result_id"].as_str().unwrap_or_else(|| panic!("{row}")).to_string();

    let shown = fixture.command().current_dir(repo.path()).args(["show", &result]).output().unwrap();
    assert_eq!(shown.status.code(), Some(0), "{shown:?}");
    assert_eq!(String::from_utf8_lossy(&shown.stdout), output, "{shown:?}");
}
