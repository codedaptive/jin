//! Exercise the evidence boundary in a real Cargo workspace.
use super::*;

#[test]
fn a_doc_test_replaces_a_matching_unversioned_203_observation() {
    use cjin_store::{Batches, Observations, SavedRun};
    let fixture = Fixture::new();
    let top = fixture.0.join("project");
    workspace(&top);
    fs::remove_file(top.join("app/tests/launch.rs")).unwrap();
    fs::write(top.join("app/src/lib.rs"), "/// ```\n/// assert_eq!(visitor::n(), 1);\n/// ```\npub fn n() -> i32 { 1 }").unwrap();
    cjin_repo_git::git_lines(&top, &["add", "."]).unwrap();
    fixture.config("[[runner]]\nname='rs'\nkind='cargo'\nroots=['app']");
    let repo = cjin_repo_git::open_repo(&top).unwrap();
    fs::create_dir_all(fixture.0.join("state")).unwrap();
    let db = cjin_store_db::open_store(&fixture.0.join("state"), &repo.id, ccsrv_db::OpenMode::Write).unwrap();
    let platform = cjin_evaluator::platform();
    let rows = [cjin_rows::Row::new(cjin_rows::DECL, "platform", &platform)];
    let test = "rs:app/doc/lib::app/src/lib.rs - n (line 1)";
    db.save_run(&SavedRun {
        test, key: &cjin_rows::registration_key(&rows), rows: &rows, outcome: "fail", duration_ms: 1,
        caller: "cjin", imports: &[], group: None, output: "", platform: &platform,
    }).unwrap();
    db.set_recorded(&platform, 1).unwrap();
    let run = prove(&fixture, true, 0);
    assert_eq!(run["tests"][0]["test"], test);
    assert_eq!(run["tests"][0]["why"], serde_json::json!(["missing Cargo build inputs"]));
    assert!(run["findings"].to_string().contains("Reopened 1 test."), "{run}");
    assert_eq!(run["ran"], 1);
    assert_eq!(prove(&fixture, false, 0)["answered"], 1);
}

#[test]
fn a_script_must_not_certify_a_program_cargo_replaces_later() {
    let fixture = Fixture::new();
    let top = fixture.0.join("project");
    workspace(&top);
    fixture.config("[[runner]]\nname='rs'\nkind='cargo'\nroots=['app']");
    let mut cargo = Command::new(env!("CARGO"));
    prepare(&fixture, &mut cargo);
    let out = cargo.args(["build", "--profile", "test", "--bin", "visitor"]).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let script = SCRIPT.replace("fn main() {", r#"fn main() {
        assert!(std::process::Command::new("../target/debug/visitor").status().unwrap().success());"#);
    fs::write(top.join("app/build.rs"), script).unwrap();
    fs::write(top.join("app/src/main.rs"), MAIN.replace("v1", "v2")).unwrap();
    let run = prove(&fixture, true, 4);
    assert!(run["refusal"].as_str().unwrap().contains("visitor during its replacement"), "{run}");
    assert_eq!(run["ran"], 0);
}
