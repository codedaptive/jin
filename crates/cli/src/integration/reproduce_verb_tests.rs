use std::fs;

use serde_json::json;

use super::reproduce_verb_support_tests::{check, invoke, probe_tool, receipt_paths};
use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

#[test]
fn reproduce_verb_receipt_records_the_checkout_tool_versions() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    let shim = Scratch::new();
    let path = probe_tool(&shim, &repo);
    let tool = path.to_str().unwrap();
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"speed\"\nkind = \"measure\"\nnumbers = {{ speed = {{}} }}\nrun = {:?}\ntools = ['{tool}']\n",
        shell_words("echo 'speed=50 ops'", "echo speed=50 ops")
    ));
    repo.commit("version fixture");
    let (code, out, err) =
        invoke(&repo, &home, &["reproduce", "--check", "speed", "--at", "HEAD", "--claim", "speed=50"]);
    assert_eq!(code, 0, "{out} {err}");
    let paths = receipt_paths(&repo, "validation/jin/speed");
    assert_eq!(paths.len(), 1, "{paths:?}");
    let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&paths[0]).unwrap()).unwrap();
    assert_eq!(receipt["tools"], json!({(tool): "2.0.0"}));
}

#[test]
fn reproduce_verb_receipt_records_outside_file_state() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    let outside = Scratch::new();
    outside.write("input", "outside contents\n");
    let path = outside.0.join("input");
    let path = path.to_str().unwrap();
    repo.write("jin.toml", &format!("{}outside = [{path:?}]\n", check()));
    repo.commit("outside fixture");

    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    let dir = "validation/jin/speed";
    let before = receipt_paths(&repo, dir);
    assert_eq!(before.len(), 1, "{before:?}");
    let first: serde_json::Value = serde_json::from_slice(&fs::read(&before[0]).unwrap()).unwrap();
    let digest = first["code"]["outside"][0]["state"]["digest"].as_str().unwrap();
    let expected = json!([{"entry": path, "state": {"kind": "file", "digest": digest}}]);
    assert_eq!(first["code"]["outside"], expected);
    let id = before[0].file_stem().unwrap().to_str().unwrap();
    repo.commit("initial receipt");

    let (code, out, err) = invoke(&repo, &home, &["reproduce", id]);
    assert_eq!(code, 0, "{out} {err}");
    let new: Vec<_> = receipt_paths(&repo, dir).into_iter().filter(|path| !before.contains(path)).collect();
    assert_eq!(new.len(), 1, "{new:?}");
    let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&new[0]).unwrap()).unwrap();
    assert_eq!(receipt["code"]["outside"], expected);
}

struct Env(&'static str);

impl Drop for Env {
    fn drop(&mut self) {
        std::env::remove_var(self.0);
    }
}

#[test]
fn reproduce_verb_receipt_records_caller_env() {
    let set = Env("JIN_WO158_REPRO_SET");
    let unset = Env("JIN_WO158_REPRO_UNSET");
    std::env::set_var(set.0, "wo158-repro-value");
    std::env::remove_var(unset.0);
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("jin.toml", &format!("{}caller_env = [{:?}, {:?}]\n", check(), set.0, unset.0));
    repo.commit("caller_env fixture");

    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    let dir = "validation/jin/speed";
    let before = receipt_paths(&repo, dir);
    assert_eq!(before.len(), 1, "{before:?}");
    let id = before[0].file_stem().unwrap().to_str().unwrap();
    repo.commit("initial receipt");

    let (code, out, err) = invoke(&repo, &home, &["reproduce", id]);
    assert_eq!(code, 0, "{out} {err}");
    let new: Vec<_> = receipt_paths(&repo, dir).into_iter().filter(|path| !before.contains(path)).collect();
    assert_eq!(new.len(), 1, "{new:?}");
    let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&new[0]).unwrap()).unwrap();
    assert_eq!(receipt["code"]["caller_env"], json!({(set.0): "e3e476717ffc42e5", (unset.0): null}), "{receipt}");
}

#[test]
fn reproduce_verb_refuses_check_file_problems() {
    let cases = [("reproducible receipt", false), ("not-clean receipt", true)];
    let mut failures = Vec::new();
    for (label, dirty) in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let home = Scratch::new();
            repo.write("jin.toml", &check());
            repo.write("src/lib.rs", "pub fn value() -> u8 { 1 }\n");
            repo.commit("measure fixture");
            if dirty {
                repo.write("src/lib.rs", "pub fn value() -> u8 { 2 }\n");
            }
            let (code, out, err) = invoke(&repo, &home, &["run"]);
            assert_eq!(code, 0, "{label}: {out} {err}");
            let paths = receipt_paths(&repo, "validation/jin/speed");
            assert_eq!(paths.len(), 1, "{label}: {paths:?}");
            let id = paths[0].file_stem().unwrap().to_str().unwrap().to_owned();
            repo.commit("initial receipt");
            repo.write("jin.toml", &format!("{}\n{}", check(), check()));
            repo.commit("duplicate check");
            let dirs = ["validation/jin/speed", ".jin/receipts/speed"];
            let snapshot = |dir| {
                let mut paths = receipt_paths(&repo, dir);
                paths.sort();
                paths
            };
            let before = dirs.map(snapshot);
            let (code, out, err) = invoke(&repo, &home, &["reproduce", &id, "--json"]);
            assert_eq!(code, 2, "{label}: {out} {err}");
            let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert!(!answer["problems"].as_array().unwrap().is_empty(), "{label}: {out}");
            assert_eq!(dirs.map(snapshot), before, "{label}: receipts changed");
        });
        if result.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "reproduce cases failed: {failures:?}");
}

#[test]
fn reproduce_verb_refuses_problems_added_during_run() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    let path = repo.0.join("jin.toml");
    // The cmd script names the path unquoted (shell_words.rs: a cmd script must not quote its own text), so the
    // path must hold no space.
    assert!(!path.display().to_string().contains(' '), "{}", path.display());
    let run = shell_words(
        &format!(
            concat!(
                r#"printf '\n[[check]]\nid = "speed"\nkind = "measure"\n"#,
                r#"numbers = {{ speed = {{}} }}\nrun = "echo speed=50"\n' >> '{}'; echo 'speed=50 ops'"#,
            ),
            path.display()
        ),
        &format!(
            concat!(
                "(echo. & echo [[check]] & echo id = 'speed' & echo kind = 'measure' & ",
                "echo numbers = {{ speed = {{}} }} & echo run = 'echo speed=50') >> {} & echo speed=50 ops",
            ),
            path.display()
        ),
    );
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"speed\"\nkind = \"measure\"\nnumbers = {{ speed = {{}} }}\nrun = {run:?}\n"
    ));
    repo.commit("measure fixture");
    let (code, out, err) = invoke(&repo, &home, &[
        "reproduce", "--check", "speed", "--at", "HEAD", "--claim", "speed=50", "--json",
    ]);
    assert_eq!(code, 2, "{out} {err}");
    let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(!answer["problems"].as_array().unwrap().is_empty(), "{out}");
}

#[test]
fn reproduce_verb_unit_json_reports_mapped_receipt_file() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("jin.toml", &check().replace("id = \"speed\"", "id = \"Unit\""));
    repo.write(".gitignore", "/.jin/\n/validation/jin/\n");
    repo.commit("measure fixture");
    let (code, out, err) = invoke(&repo, &home, &[
        "reproduce", "--check", "Unit", "--at", "HEAD", "--claim", "speed=50", "--json",
    ]);
    assert_eq!(code, 0, "{out} {err}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    let id = value["check"]["receipt"].as_str().unwrap();
    let file = format!("validation/jin/unit-4e545960f1bffc13/{id}.json");
    assert_eq!(value["check"]["receipt_file"], file);
    assert!(repo.0.join(&file).is_file(), "{out}");
}

#[test]
fn reproduce_verb_repeats_receipts_and_claims() {
    let cases = [
        ("receipt default", None, None, false, 1, false),
        ("other code", None, None, false, 1, false),
        ("receipt wide", None, Some("60%"), false, 0, true),
        ("claim disagreement", Some("speed=100"), None, false, 1, false),
        ("claim agreement", Some("speed=52"), None, false, 0, true),
        ("claim different unit", Some("speed=52 km"), None, false, 1, false),
        ("receipt json", None, None, true, 1, false),
        ("missing receipt", None, None, false, 2, false),
    ];
    let mut failures = Vec::new();
    for (label, claim, tolerance, json_output, expected_code, agreed) in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let home = Scratch::new();
            repo.write("jin.toml", &check());
            repo.write(".gitignore", "target/\nout/\nlocal.txt\n");
            if label == "other code" {
                repo.write("src/lib.rs", "pub fn value() -> u8 { 1 }\n");
            }
            if claim.is_none() && label != "missing receipt" {
                repo.write("local.txt", "here only\n");
            }
            repo.commit("measure fixture");
            let dir = "validation/jin/speed";
            let id = if claim.is_none() && label != "missing receipt" {
                let (code, out, err) = invoke(&repo, &home, &["run"]);
                assert_eq!(code, 0, "{label}: {out} {err}");
                let paths = receipt_paths(&repo, dir);
                assert_eq!(paths.len(), 1, "{label}: {paths:?}");
                let id = paths[0].file_stem().unwrap().to_str().unwrap().to_owned();
                repo.commit("initial receipt");
                id
            } else {
                "0123456789abcdef".to_owned()
            };
            if label == "other code" {
                repo.write("src/lib.rs", "pub fn value() -> u8 { 1 }\n// changed covered code\n");
                repo.commit("change covered code");
            }
            let before = receipt_paths(&repo, dir);
            let local_before = receipt_paths(&repo, ".jin/receipts/speed");
            let snapshot = |dir: &str| {
                let path = repo.0.join(dir);
                let mut files = if path.exists() {
                    fs::read_dir(path).unwrap().map(|entry| {
                        let path = entry.unwrap().path();
                        (path.file_name().unwrap().to_owned(), fs::read(&path).unwrap())
                    }).collect::<Vec<_>>()
                } else {
                    Vec::new()
                };
                files.sort();
                files
            };
            let other_before = (label == "other code").then(|| {
                (snapshot(dir), snapshot(".jin/receipts/speed"))
            });
            let mut args = vec!["reproduce"];
            if let Some(claim) = claim {
                args.extend(["--check", "speed", "--at", "HEAD", "--claim", claim]);
            } else {
                args.push(&id);
            }
            if let Some(tolerance) = tolerance {
                args.extend(["--tolerance", tolerance]);
            }
            if json_output {
                args.push("--json");
            }
            let (code, out, err) = invoke(&repo, &home, &args);
            assert_eq!(code, expected_code, "{label}: {out} {err}");
            if label == "missing receipt" {
                assert_eq!(receipt_paths(&repo, dir), before);
                assert_eq!(receipt_paths(&repo, ".jin/receipts/speed"), local_before);
                return;
            }
            if label == "receipt default" || label == "other code" {
                for expected in [
                    "  past the tolerance: speed 100 ops then 50 ops".to_owned(),
                    format!("did not reproduce receipt {id} within 10%"),
                ] {
                    assert!(out.lines().any(|line| line == expected), "{label}: {out}");
                }
            }
            if let Some((validation_before, store_before)) = other_before {
                assert!(!out.lines().any(|line| line.starts_with("  receipt not kept")), "{label}: {out}");
                assert_eq!(snapshot(dir), validation_before, "{label}: validation receipts changed");
                let store_after = snapshot(".jin/receipts/speed");
                assert!(
                    store_before.iter().all(|entry| store_after.contains(entry)),
                    "{label}: existing store receipts changed"
                );
                let new: Vec<_> = receipt_paths(&repo, ".jin/receipts/speed")
                    .into_iter().filter(|path| !local_before.contains(path)).collect();
                assert_eq!(new.len(), 1, "{label}: {new:?}");
                let new_id = new[0].file_stem().unwrap().to_str().unwrap();
                let (code, out, err) = invoke(&repo, &home, &["show", new_id]);
                assert_eq!(code, 0, "{label}: {out} {err}");
                assert!(out.contains(new_id), "{label}: {out}");
                return;
            }
            if json_output {
                let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
                assert_eq!(answer["verb"], "reproduce");
                assert_eq!(answer["agreed"], false);
                assert_eq!(answer["tolerance"], 0.1);
                assert_eq!(answer["exit"], 1);
            }
            let new: Vec<_> = receipt_paths(&repo, dir).into_iter().filter(|path| !before.contains(path)).collect();
            assert_eq!(new.len(), 1, "{label}: {new:?}");
            let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&new[0]).unwrap()).unwrap();
            let repeats = match claim {
                Some("speed=100") => json!({"claim": {"name": "speed", "value": 100.0, "unit": "ops"}}),
                Some("speed=52") => json!({"claim": {"name": "speed", "value": 52.0, "unit": "ops"}}),
                Some("speed=52 km") => json!({"claim": {"name": "speed", "value": 52.0, "unit": "km"}}),
                None => json!({"receipt": id}),
                _ => unreachable!(),
            };
            assert_eq!(receipt["reproduces"], json!({
                "repeats": repeats,
                "tolerance": if tolerance.is_some() { 0.6 } else { 0.1 },
                "agreed": agreed,
            }), "{label}: {receipt}");
            assert_eq!(receipt["numbers"], json!([{"name": "speed", "value": 50.0, "unit": "ops"}]), "{label}");
        });
        if result.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "reproduce cases failed: {failures:?}");
}

#[test]
fn reproduce_verb_fix_for_an_adhoc_receipt_with_no_commit_runs_its_words() {
    // No commit yet, so the ad hoc run's receipt names none (run_inputs_for: `None` before the first commit).
    let repo = Scratch::repo();
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run", "--json", "--", "sh", "-c", "exit 0"]);
    assert_eq!(code, 0, "{out} {err}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    let id = value["checks"][0]["receipt"].as_str().unwrap().to_owned();
    let (code, out, err) = invoke(&repo, &home, &["reproduce", &id]);
    assert_eq!(code, 2, "{out} {err}");
    assert_eq!(
        out.lines().last(),
        Some("next: it cannot be reproduced: run the check again: ccjin run -- sh -c 'exit 0'"),
        "{out} {err}"
    );
}
