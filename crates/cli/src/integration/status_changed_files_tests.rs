//! Status handles invalid directory files and invalid or unreadable store copies, before or after indexing.

use std::fs;

use super::{publish_receipt::publish_receipt, publish_receipt_on_platform::publish_receipt_on_platform};
use super::scratch_repo::{Scratch, CHECK};
use receipts::Verdict;

#[test]
fn status_refuses_a_directory_file_that_is_not_a_receipt() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    // Same length and modification time, so the index still stands; the file's text no longer hashes to its id.
    let file = repo.0.join("validation/jin/demo").join(format!("{id}.json"));
    let modified = fs::metadata(&file).unwrap().modified().unwrap();
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replacen("\"proven\"", "\"failed\"", 1)).unwrap();
    fs::File::options().write(true).open(&file).unwrap().set_modified(modified).unwrap();
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 2, "{out} {err}");
    assert!(out.contains(&format!("validation/jin/demo/{id}.json")), "{out} {err}");
    assert!(out.contains("so it is not a receipt"), "{out} {err}");
}

#[test]
fn status_ignores_a_store_file_that_is_not_a_receipt() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("src/a.txt", "two\n");
    fs::remove_file(repo.0.join("validation/jin/demo").join(format!("{id}.json"))).unwrap();
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("\"changed\":[\"src/a.txt\"]"), "{out}");

    let file = repo.0.join(".jin/receipts/demo").join(format!("{id}.json"));
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replacen("\"proven\"", "\"failed\"", 1)).unwrap();
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["problems"], serde_json::json!([]), "{out}");
    let notes = report["checks"][0]["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{out}");
    let note = notes[0].as_str().unwrap();
    assert!(note.starts_with(&format!("store copy of receipt {id} is not a receipt: ")), "{out}");
    assert!(!note.ends_with(" (as of the last index build)"), "{out}");
    assert!(note.contains(&format!(".jin/receipts/demo/{id}.json")), "{out}");
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert_eq!(out.lines().last(), Some("next: ccjin run"), "{out}");
}

#[test]
fn status_ignores_a_bad_store_receipt_from_another_platform() {
    let repo = Scratch::fixture();
    let platform = receipts::current_platform();
    let other_platform = if platform == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" };
    repo.write("src/a.txt", "two\n");
    let id = publish_receipt_on_platform(&repo.0, CHECK, receipts::Verdict::Proven, &[], other_platform);
    fs::remove_file(repo.0.join("validation/jin/demo").join(format!("{id}.json"))).unwrap();
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["checks"][0]["receipt"], id, "{out}");

    let file = repo.0.join(".jin/receipts/demo").join(format!("{id}.json"));
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replacen("\"proven\"", "\"failed\"", 1)).unwrap();
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["checks"][0]["receipt"], serde_json::Value::Null, "{out}");
    assert_eq!(
        report["checks"][0]["reason"],
        format!("no receipt for this code made here ({platform}, with this machine's tool versions)"),
        "{out}"
    );
    assert_eq!(report["problems"], serde_json::json!([]), "{out}");
    let notes = report["checks"][0]["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{out}");
    assert!(notes[0].as_str().unwrap().starts_with(&format!("store copy of receipt {id} is not a receipt: ")), "{out}");
}

#[test]
fn status_notes_store_copy_refused_at_index_with_good_twin() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    let file = repo.0.join(".jin/receipts/demo").join(format!("{id}.json"));
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replacen("\"proven\"", "\"failed\"", 1)).unwrap();
    fs::remove_file(repo.0.join(".jin/index.json")).unwrap();

    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["checks"][0]["verdict"], "proven", "{out}");
    assert_eq!(report["checks"][0]["receipt"], id, "{out}");
    assert_eq!(report["problems"], serde_json::json!([]), "{out}");
    let notes = report["checks"][0]["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{out}");
    assert!(notes[0].as_str().unwrap().starts_with(&format!("store copy of receipt {id} is not a receipt: ")), "{out}");
    assert!(notes[0].as_str().unwrap().ends_with(" (as of the last index build)"), "{out}");
}

#[test]
fn status_notes_store_copy_refused_at_index_without_twin() {
    let baseline = Scratch::fixture();
    let baseline_id = publish_receipt(&baseline.0, CHECK, Verdict::Proven, &[]);
    baseline.write("src/a.txt", "two\n");
    fs::remove_file(baseline.0.join("validation/jin/demo").join(format!("{baseline_id}.json"))).unwrap();
    fs::remove_dir_all(baseline.0.join(".jin")).unwrap();
    let (code, out, err) = baseline.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let expected: serde_json::Value = serde_json::from_str(&out).unwrap();

    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("src/a.txt", "two\n");
    fs::remove_file(repo.0.join("validation/jin/demo").join(format!("{id}.json"))).unwrap();
    let file = repo.0.join(".jin/receipts/demo").join(format!("{id}.json"));
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replacen("\"proven\"", "\"failed\"", 1)).unwrap();
    fs::remove_file(repo.0.join(".jin/index.json")).unwrap();

    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["checks"][0]["reason"], expected["checks"][0]["reason"], "{out}");
    assert_eq!(report["checks"][0]["receipt"], expected["checks"][0]["receipt"], "{out}");
    assert_eq!(report["problems"], serde_json::json!([]), "{out}");
    let notes = report["checks"][0]["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{out}");
    assert!(notes[0].as_str().unwrap().starts_with(&format!("store copy of receipt {id} is not a receipt: ")), "{out}");
    assert!(notes[0].as_str().unwrap().ends_with(" (as of the last index build)"), "{out}");
}

#[test]
fn status_ignores_store_copy_directory_when_building_index() {
    let baseline = Scratch::fixture();
    let baseline_id = publish_receipt(&baseline.0, CHECK, Verdict::Proven, &[]);
    baseline.write("src/a.txt", "two\n");
    fs::remove_file(baseline.0.join("validation/jin/demo").join(format!("{baseline_id}.json"))).unwrap();
    fs::remove_dir_all(baseline.0.join(".jin")).unwrap();
    let (code, out, err) = baseline.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let expected: serde_json::Value = serde_json::from_str(&out).unwrap();

    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("src/a.txt", "two\n");
    fs::remove_file(repo.0.join("validation/jin/demo").join(format!("{id}.json"))).unwrap();
    let file = repo.0.join(".jin/receipts/demo").join(format!("{id}.json"));
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    fs::remove_file(repo.0.join(".jin/index.json")).unwrap();

    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["checks"][0]["reason"], expected["checks"][0]["reason"], "{out}");
    assert_eq!(report["checks"][0]["receipt"], expected["checks"][0]["receipt"], "{out}");
    assert_eq!(report["checks"][0]["notes"], serde_json::json!([]), "{out}");
    assert_eq!(report["problems"], serde_json::json!([]), "{out}");
}

#[test]
fn status_reports_an_unreadable_store_receipt() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("src/a.txt", "two\n");
    fs::remove_file(repo.0.join("validation/jin/demo").join(format!("{id}.json"))).unwrap();
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("\"changed\":[\"src/a.txt\"]"), "{out}");

    let file = repo.0.join(".jin/receipts/demo").join(format!("{id}.json"));
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    let read_error = fs::read(&file).unwrap_err().to_string();
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["checks"][0]["changed"], serde_json::json!([]), "{out}");
    assert_eq!(report["checks"][0]["reason"], format!("receipt {id} cannot be read: {read_error}"), "{out}");
    assert_eq!(report["checks"][0]["notes"], serde_json::json!([]), "{out}");
}
