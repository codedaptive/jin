//! Status takes a stale receipt's covered files from its file (`receipts::receipt_files`), not the store's copy.

use std::fs;

use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use receipts::Verdict;

#[test]
fn status_reads_the_changed_files_from_the_receipt_file() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("src/a.txt", "two\n");
    // Publish saved the store's index, holding the receipt's files in memory.
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("\"changed\":[\"src/a.txt\"]"), "{out}");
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

#[cfg(unix)]
#[test]
fn status_reports_an_unreadable_store_receipt() {
    use std::os::unix::fs::PermissionsExt;

    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("src/a.txt", "two\n");
    fs::remove_file(repo.0.join("validation/jin/demo").join(format!("{id}.json"))).unwrap();
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("\"changed\":[\"src/a.txt\"]"), "{out}");

    let file = repo.0.join(".jin/receipts/demo").join(format!("{id}.json"));
    let permissions = fs::metadata(&file).unwrap().permissions();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    let read_error = fs::read(&file);
    let (code, out, err) = repo.run(&["status", "--json"]);
    fs::set_permissions(&file, permissions).unwrap();
    let read_error = read_error.unwrap_err().to_string();
    assert_eq!(code, 6, "{out} {err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["checks"][0]["changed"], serde_json::json!([]), "{out}");
    assert_eq!(report["checks"][0]["reason"], format!("receipt {id} cannot be read: {read_error}"), "{out}");
}
