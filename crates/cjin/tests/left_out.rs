// codechi:test rit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/sparse_repo.rs"]
mod sparse_repo;

use scratch_ting::ScratchTing;
use sparse_repo::sparse_repo;

#[test]
fn cargo_build_listing_a_sparse_folder_gives_no_result_on_either_proof() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    sparse_repo(top, &["crates"]);
    let ting = ScratchTing::new();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let mut failures = Vec::new();
    for proof in 1..=2 {
        let out = ting.cjin().current_dir(top).env("CARGO_TARGET_DIR", top.join("target"))
            .args(["prove", "--level", "zut", "--json"]).output().unwrap();
        let report: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("proof {proof}: {e}: {out:?}"));
        let matches = report["left_out"].as_array().into_iter().flatten().filter(|entry| {
            entry["path"] == "zone/left" && entry["test"] == "rs:crates/a/test/value::one"
        }).count();
        eprintln!("proof {proof}: {} {report}", out.status);
        if !out.status.success() || report["exit"] != 0 || report["ran"] != 0 || matches != 1 {
            failures.push(format!("proof {proof}: {} {report}", out.status));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
