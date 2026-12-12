use std::fs;

use super::checks_verb_tests::checks;
use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};

#[test]
fn checks_reports_bad_receipt_signatures() {
    let mut failures = Vec::new();
    for case in ["zeroed", "missing", "other build"] {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::fixture();
            let id = publish_receipt(&repo.0, CHECK, receipts::Verdict::Proven, &[]);
            let other_id = publish_receipt(
                &repo.0,
                &CHECK.replace("\"demo\"", "\"other\""),
                receipts::Verdict::Proven,
                &[],
            );
            let relative = format!("validation/jin/demo/{id}.json");
            let good = format!("validation/jin/other/{other_id}.json");
            let path = repo.0.join(&relative);
            let original = fs::read_to_string(&path).unwrap();
            let mut receipt: serde_json::Value = serde_json::from_str(&original).unwrap();
            let object = receipt.as_object_mut().unwrap();
            match case {
                "zeroed" => {
                    let signature = object["signature"].as_str().unwrap();
                    object.insert("signature".into(), "0".repeat(signature.len()).into());
                }
                "missing" => {
                    object.remove("signature").unwrap();
                }
                "other build" => {
                    object.insert("signature".into(), receipts::sign(&id, "other-build").into());
                }
                _ => unreachable!(),
            }
            let mut text = if original.trim().contains('\n') {
                serde_json::to_string_pretty(&receipt).unwrap()
            } else {
                serde_json::to_string(&receipt).unwrap()
            };
            if original.ends_with('\n') {
                text.push('\n');
            }
            fs::write(path, text).unwrap();

            let (plain_code, plain, plain_err) = checks(&repo.0, false);
            let (json_code, json, json_err) = checks(&repo.0, true);
            assert_eq!(plain_code, 2, "{case}: {plain} {plain_err}");
            assert_eq!(json_code, 2, "{case}: {json} {json_err}");
            assert!(plain.lines().any(|line| line.starts_with(&format!("{relative}:1:1"))), "{case}: {plain}");
            assert!(!plain.contains(&good), "{case}: {plain}");
            assert!(json.contains(&format!("\"file\":\"{relative}\"")), "{case}: {json}");
            assert!(!json.contains(&good), "{case}: {json}");
            let output: serde_json::Value = serde_json::from_str(&json).unwrap();
            let problems = output["problems"].as_array().unwrap();
            assert_eq!(problems.len(), 1, "{case}: {json}");
            assert_eq!(problems[0]["file"], relative, "{case}: {json}");
            let what = if case == "missing" {
                "has no signature, so it proves nothing"
            } else {
                "does not match its build"
            };
            assert!(problems[0]["what"].as_str().unwrap().contains(what), "{case}: {json}");
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
