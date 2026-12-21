// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/sparse_repo.rs"]
mod sparse_repo;

use scratch_ting::ScratchTing;
use sparse_repo::sparse_repo;

#[test]
fn a_sparse_prove_names_a_left_out_cargo_root_once_and_exits_4() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    sparse_repo(top, &["crates/a", "crates/b"]);
    assert!(!top.join("crates/b").exists());
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let out = ting.cjin().current_dir(top).env("CARGO_TARGET_DIR", top.join("target"))
        .args(["prove", "--level", "rit", "--json"]).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(4), "{said}");
    for fault in ["no Cargo package", "no-package"] {
        assert!(!said.contains(fault), "{fault}: {said}");
    }
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {said}"));
    assert_eq!(report["exit"], 4, "{said}");
    assert_eq!(report["fault"]["reason"], "left-out", "{said}");
    assert_eq!(report["fault"]["slower_path"], "prove in a folder that holds it: rs:crates/b", "{said}");
    let named = "rs:crates/b was not listed: this folder leaves it out, so repo rit gets no receipt.";
    let lines = report["findings"].as_array().into_iter().flatten().filter_map(|line| line.as_str());
    assert_eq!(lines.filter(|line| line.starts_with(named)).count(), 1, "{said}");
    assert_eq!(said.matches("crates/b was not listed").count(), 1, "{said}");
}
