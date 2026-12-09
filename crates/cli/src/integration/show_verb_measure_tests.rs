use std::fs;

use super::run_verb_support_tests::{invoke, word};
use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

#[test]
fn show_verb_measure_shows_receipt_numbers() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"measure\"\nnumbers = {{ speed = {{}} }}\nrun = {:?}\n",
        shell_words("echo 'speed=100 ops'", "echo speed=100 ops")
    ));
    repo.commit("measure fixture");
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(word(&out, "proven"), "{out}");

    let paths: Vec<_> = fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    assert_eq!(paths.len(), 1, "{paths:?}");
    let id = paths[0].file_stem().unwrap().to_str().unwrap();
    let (code, out, err) = invoke(&repo, &home, &["show", id]);
    assert_eq!(code, 0, "{out} {err}");
    let numbers = out.lines().position(|line| line == "numbers  speed=100 ops");
    assert!(numbers.is_some(), "missing numbers line: {out}");
    let log = out.lines().position(|line| line.starts_with("log      ")).unwrap();
    assert!(numbers.unwrap() < log, "{out}");

    let (code, out, err) = invoke(&repo, &home, &["show", id, "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
    let numbers = answer["numbers"].as_array().unwrap();
    assert_eq!(numbers.len(), 1);
    assert_eq!(numbers[0]["name"], "speed");
    assert_eq!(numbers[0]["value"].as_f64(), Some(100.0));
    assert_eq!(numbers[0]["unit"], "ops");
}
