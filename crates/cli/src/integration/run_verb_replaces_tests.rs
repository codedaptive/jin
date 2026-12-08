use std::fs;

use serde_json::{json, Value};

use super::scratch_repo::{Scratch, CHECK};

fn first_fresh_run() -> (Scratch, String) {
    let repo = Scratch::fixture();
    repo.write("jin.toml", &format!("{CHECK}fresh = true\n"));
    repo.write(".gitignore", "/.jin/\n");
    repo.commit("fresh check");
    let (code, out, err) = repo.run(&["run", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let json: Value = serde_json::from_str(&out).unwrap();
    let id = json["checks"][0]["receipt"].as_str().unwrap().to_string();
    (repo, id)
}

#[test]
fn same_key_fresh_rerun_names_the_earlier_receipt() {
    let (repo, first) = first_fresh_run();
    let (code, out, err) = repo.run(&["run", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    let second = answer["checks"][0]["receipt"].as_str().unwrap();
    assert_ne!(second, first);
    // This tree's publish still removes same-key receipts, which spec s7 keeps; this run names the earlier one either way.
    let dir = repo.0.join("validation/jin/demo");
    let receipt: Value = serde_json::from_slice(&fs::read(dir.join(format!("{second}.json"))).unwrap()).unwrap();
    assert_eq!(receipt["replaces"], json!([first]));
}

#[test]
fn plain_fresh_rerun_is_not_once_disputed() {
    let (repo, first) = first_fresh_run();
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(!out.contains("once disputed"), "{out}");
    let dir = repo.0.join("validation/jin/demo");
    let files: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "json")).collect();
    let second = files.iter().find(|p| p.file_stem().unwrap().to_str().unwrap() != first).unwrap();
    let receipt: Value = serde_json::from_slice(&fs::read(second).unwrap()).unwrap();
    assert_eq!(receipt["replaces"], json!([first]));
    assert!(receipt.get("settles").is_none(), "{receipt}");
    let (code, out, err) = repo.run(&["status", "--max-age", "1h"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(!out.contains("once disputed"), "{out}");
    let (code, out, err) = repo.run(&["status", "--max-age", "1h", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(answer["checks"][0]["settles"], json!([]));
    assert!(out.contains(&format!("\"replaces\":[\"{first}\"],\"settles\":[]")), "{out}");
}
