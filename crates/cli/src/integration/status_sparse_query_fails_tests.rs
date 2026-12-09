//! A failed jj sparse query cannot leave a receipt standing for status, show or checks.

use std::fs;

use super::scratch_repo::Scratch;

#[test]
fn status_unproven_when_sparse_query_fails() {
    #[cfg(unix)]
    if !super::child_path::child_path("integration::status_sparse_query_fails_tests::status_unproven_when_sparse_query_fails", true) {
        return;
    }
    let repo = Scratch::repo();
    let program = if cfg!(windows) { "git status" } else { "true" };
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"{program}\"\ncovers = [\"src\"]\n"
    ));
    repo.write(".gitignore", "/.jin/\n");
    repo.write("src/a.txt", "one\n");
    repo.commit("fixture");

    let (code, out, err) = repo.run(&["run", "demo"]);
    assert_eq!(code, 0, "{out} {err}");
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let before: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(before["checks"].as_array().unwrap().len(), 1, "{out}");
    assert_eq!(before["checks"][0]["id"], "demo", "{out}");
    assert_eq!(before["checks"][0]["verdict"], "proven", "{out}");
    let receipt = before["checks"][0]["receipt"].as_str().unwrap();
    assert!(!receipt.is_empty(), "{out}");
    assert!(repo.0.join(format!("validation/jin/demo/{receipt}.json")).is_file());

    fs::create_dir(repo.0.join(".jj")).unwrap();
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let after: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(after["checks"].as_array().unwrap().len(), 1, "{out}");
    assert_eq!(after["checks"][0]["id"], "demo", "{out}");
    assert_eq!(after["checks"][0]["verdict"], "unproven", "{out}");
    assert!(after["checks"][0]["receipt"].is_null(), "{out}");
    let reason = after["checks"][0]["reason"].as_str().unwrap();
    assert!(reason.contains("could not tell which paths are absent from the folder"), "{reason}");
    #[cfg(unix)]
    assert!(reason.contains("jj sparse list failed"), "{reason}");
    #[cfg(not(unix))]
    assert!(reason.contains("jj could not run") || reason.contains("jj sparse list failed"), "{reason}");

    let (code, out, err) = repo.run(&["show", "demo"]);
    assert_eq!(code, 5, "{out} {err}");
    assert!(!out.contains(receipt) && !err.contains(receipt), "{out} {err}");
    assert!(out.contains("covers cannot be read") || err.contains("covers cannot be read"), "{out} {err}");

    let (_, out, err) = repo.run(&["checks"]);
    assert!(out.contains("demo"), "{out} {err}");
    assert!(!out.contains(receipt) && !err.contains(receipt), "{out} {err}");
}
