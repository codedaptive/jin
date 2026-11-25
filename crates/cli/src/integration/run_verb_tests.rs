use std::fs;

use super::run_verb_support_tests::{cargo_repo, invoke, shared_receipt, snapshot, word, FAILING, PASSING};
use super::scratch_repo::Scratch;

#[test]
#[cfg(unix)]
fn run_verb_receipt_records_the_tools_the_run_asked() {
    use std::os::unix::fs::PermissionsExt;

    let cases: [(&str, &[&str], u8, Option<&str>); 3] = [
        ("sealed", &["run", "--sealed"], 0, Some("2.0.0")),
        ("unsealed", &["run"], 0, Some("1.0.0")),
        ("never starts", &["run"], 3, None),
    ];
    let mut failures = Vec::new();
    for (name, args, expected_code, version) in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let home = Scratch::new();
            let shim = Scratch::new();
            let path = shim.0.join("probe-tool");
            shim.write("probe-tool", &format!(
                "#!/bin/sh\nif [ \"$(pwd -P)\" = '{}' ]; then echo 'probe-tool 1.0.0'; else echo 'probe-tool 2.0.0'; fi\n",
                repo.0.canonicalize().unwrap().display()
            ));
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
            let tool = if version.is_some() { path.to_str().unwrap() } else { "tn-zit-no-such-tool" };
            repo.write("tensile.toml", &format!(
                "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"sh -c 'exit 0'\"\ntools = [\"{tool}\"]\n"
            ));
            repo.commit("version fixture");
            let (code, out, err) = invoke(&repo, &home, args);
            assert_eq!(code, expected_code, "{name}: {out} {err}");
            let actual = if version.is_some() {
                serde_json::to_value(shared_receipt(&repo).tools).unwrap()
            } else {
                let files: Vec<_> = fs::read_dir(repo.0.join(".tensile/receipts/demo")).unwrap()
                    .map(|entry| entry.unwrap().path())
                    .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
                    .collect();
                assert_eq!(files.len(), 1, "{name}: {files:?}");
                let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&files[0]).unwrap()).unwrap();
                receipt["tools"].clone()
            };
            let expected = version.map_or_else(|| serde_json::json!({}), |v| serde_json::json!({(tool): v}));
            assert_eq!(actual, expected, "{name}");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "version cases failed: {failures:?}");
}

#[test]
fn run_verb_failed_check_writes_shared_receipt_and_log() {
    let repo = cargo_repo(FAILING);
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 1, "{out} {err}");
    let receipt = shared_receipt(&repo);
    assert_eq!(receipt.outcome.verdict, receipts::Verdict::Failed, "{out} {err}");
    let log = fs::read(repo.0.join(format!(".tensile/logs/{}.log", receipt.id))).unwrap();
    assert_eq!(String::from_utf8_lossy(&log).chars().count() as u64, receipt.log.chars);
}

#[test]
fn run_verb_failed_selection_keeps_partial_receipt_local() {
    let repo = cargo_repo(FAILING);
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 1, "{out} {err}");
    let shared = snapshot(&repo.0.join("validation/tensile"));
    let local = snapshot(&repo.0.join(".tensile/receipts/demo"));
    repo.write("src/lib.rs", PASSING);
    let (code, out, err) = invoke(&repo, &home, &["run", "demo", "--failed"]);
    assert_eq!(code, 6, "{out} {err}");
    assert_eq!(snapshot(&repo.0.join("validation/tensile")), shared);
    let after = snapshot(&repo.0.join(".tensile/receipts/demo"));
    assert!(after.keys().any(|p| p.extension().is_some_and(|e| e == "json") && !local.contains_key(p)), "{after:?}");
}

#[test]
fn run_verb_reports_gone_test_in_output_and_receipt() {
    let repo = cargo_repo(PASSING);
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    repo.commit("passing receipt");
    repo.write("src/lib.rs", "#[test] fn t_a() {}\n");
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(word(&out, "t_b"), "{out}");
    assert_eq!(shared_receipt(&repo).tests.missing, vec!["t_b"]);
}

#[test]
fn run_verb_adhoc_command_keeps_only_local_receipt() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run", "--", "sh", "-c", "exit 0"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(!repo.0.join("validation/tensile").exists());
    assert!(snapshot(&repo.0.join(".tensile/receipts")).keys().any(|p| p.extension().is_some_and(|e| e == "json")));
}

#[test]
fn run_verb_missing_tool_does_not_publish_shared_receipt() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("tensile.toml", "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"sh -c 'exit 0'\"\ntools = [\"tn-zit-no-such-tool\"]\n");
    repo.add("tensile.toml");
    let before = snapshot(&repo.0.join("validation/tensile"));
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 3, "{out} {err}");
    assert!(word(&out, "tn-zit-no-such-tool"), "{out}");
    assert_eq!(snapshot(&repo.0.join("validation/tensile")), before);
}
