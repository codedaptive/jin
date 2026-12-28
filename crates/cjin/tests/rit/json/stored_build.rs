// codechi:test rit
use super::*;
use cjin_store::Observations;
use cjin_store_db::open_store;

#[test]
fn prove_stores_the_cjin_build_on_each_observation() {
    let (fixture, repo) = python_repo();
    let mut command = fake_command(&fixture);
    let id = option_env!("CJIN_BUILD").map(str::to_owned).unwrap_or_else(|| {
        cjin_rows::exe_digest(std::fs::File::open(command.get_program()).unwrap()).unwrap()
    });
    let out = command.current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .args(["prove", "--level", "zut", "--full", "--because", "record the build", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["exit"], 0);

    let repo_id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
    let observed = open_store(&fixture.0, cjin_store_db::repo_folder_name(&repo_id, cfg!(windows)), &repo_id, ccsrv_db::OpenMode::ReadOnly).unwrap()
        .observations_of(&["py:z/test_a.py::test_a".into()]).unwrap();
    assert!(!observed.is_empty(), "{observed:?}");
    let expected = format!("cjin {} ({id})", env!("CARGO_PKG_VERSION"));
    for seen in observed.values() {
        let (damaged, rows) = split(seen);
        assert!(damaged.is_empty(), "{seen:?}");
        assert!(!rows.is_empty());
        for row in rows {
            let Some(build) = &row.cjin else { panic!("{row:?}") };
            assert_eq!(build, &expected);
        }
    }
}
