use std::fs;

use super::run_verb_support_tests::{invoke, word};
use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

#[test]
fn run_verb_measure_records_and_reports_numbers() {
    let cases = [
        ("proven", "{}", "speed=100 ops", 0, true),
        ("failed", "{ max = 10 }", "speed=100 ops", 1, true),
        ("broken", "{}", "other=1", 5, false),
    ];
    let mut failures = Vec::new();
    for (verdict, limit, printed, expected_code, has_number) in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let home = Scratch::new();
            repo.write("tensile.toml", &format!(
                "[[check]]\nid = \"demo\"\nkind = \"measure\"\nnumbers = {{ speed = {limit} }}\nrun = {:?}\n",
                shell_words(&format!("echo '{printed}'"), &format!("echo {printed}"))
            ));
            repo.commit("measure fixture");
            let (code, out, err) = invoke(&repo, &home, &["run"]);
            assert_eq!(code, expected_code, "{verdict}: {out} {err}");
            assert!(word(&out, verdict), "{verdict}: {out}");

            let paths: Vec<_> = fs::read_dir(repo.0.join("validation/tensile/demo")).unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
                .collect();
            assert_eq!(paths.len(), 1, "{verdict}: {paths:?}");
            let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&paths[0]).unwrap()).unwrap();
            assert_eq!(receipt["outcome"]["verdict"], verdict);
            if !has_number {
                assert!(receipt.get("numbers").is_none_or(|n| n.as_array().is_some_and(|a| a.is_empty())), "{receipt}");
                return;
            }
            let mut numbers = vec![receipt["numbers"].clone()];
            if has_number {
                assert!(out.lines().any(|line| line == "  numbers: speed=100 ops"), "{out}");
                let (code, json, err) = invoke(&repo, &home, &["run", "--json"]);
                assert_eq!(code, expected_code, "{json} {err}");
                let answer: serde_json::Value = serde_json::from_str(&json).unwrap();
                assert_eq!(answer["checks"][0]["verdict"], verdict);
                numbers.push(answer["checks"][0]["numbers"].clone());
            }
            for array in numbers {
                let array = array.as_array().unwrap();
                assert_eq!(array.len(), 1);
                assert_eq!(array[0]["name"], "speed");
                assert_eq!(array[0]["value"].as_f64(), Some(100.0));
                assert_eq!(array[0]["unit"], "ops");
            }
        });
        if result.is_err() {
            failures.push(verdict);
        }
    }
    assert!(failures.is_empty(), "measure cases failed: {failures:?}");
}
