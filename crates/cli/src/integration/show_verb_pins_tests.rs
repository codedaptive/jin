use std::fs;

use super::run_verb_support_tests::{invoke, word};
use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

#[test]
fn show_verb_lists_the_pins_a_stored_receipt_took_in() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrunner = \"cargo\"\nrun = {:?}\ncovers = [\"src\"]\n",
        shell_words("exit 0", "exit 0")
    ));
    repo.write("src/lib.rs", "covered\n");
    repo.write("Cargo.lock", "pinned\n");
    repo.commit("pins fixture");

    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(word(&out, "proven"), "{out}");
    let paths: Vec<_> = fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    assert_eq!(paths.len(), 1, "{paths:?}");
    let id = paths[0].file_stem().unwrap().to_str().unwrap();
    let digests: serde_json::Value = serde_json::from_slice(
        &fs::read(repo.0.join(format!(".jin/digests/{id}.json"))).unwrap(),
    ).unwrap();
    assert!(digests.get("Cargo.lock").is_some(), "receipt did not take in Cargo.lock: {digests}");

    let (code, out, err) = invoke(&repo, &home, &["show", id]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.lines().any(|line| line == "pins     Cargo.lock"), "missing pins line: {out}");

    let (code, out, err) = invoke(&repo, &home, &["show", id, "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(answer["code"]["pins"], serde_json::json!(["Cargo.lock"]));

    let (code, out, err) = invoke(&repo, &home, &["show", "demo"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.lines().any(|line| line == "pins     Cargo.lock"), "missing pins line: {out}");
}
