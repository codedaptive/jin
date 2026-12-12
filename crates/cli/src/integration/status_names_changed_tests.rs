use std::fs;

use super::scratch_repo::Scratch;

const CHECK: &str = "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"git status\"\ncovers = [\"src/\"]\n";

fn status_names_changed(dirty: bool, sidecar: bool) {
    let repo = Scratch::repo();
    repo.write(".gitignore", "/.jin/\n/validation/\n");
    repo.write("jin.toml", CHECK);
    repo.write("src/a.txt", "one\n");
    repo.commit("base");
    if dirty {
        repo.write("src/a.txt", "uncommitted\n");
    }
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 0, "{out} {err}");
    let original = fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|ext| ext == "json")).unwrap();
    let receipt = receipts::read_receipt_file(&original).unwrap();
    assert_eq!(receipt.code.clean, Some(!dirty));
    let id = receipt.id;
    if !sidecar {
        fs::remove_dir_all(repo.0.join(".jin")).unwrap();
    }
    repo.write("src/a.txt", "changed\n");
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    let check = &report["checks"][0];
    assert_eq!(check["verdict"], "unproven", "{out}");
    if dirty && !sidecar {
        assert_eq!(check["changed"], serde_json::json!([]), "{out}");
        assert_eq!(check["changed_not_known"], true, "{out}");
        let (_, text, _) = repo.run(&["status"]);
        assert!(text.contains(&format!("the covered code changed since receipt {id} (proven); which files is not known here; ccjin run runs the check again")), "{text}");
        let (code, out, err) = repo.run(&["run"]);
        assert_eq!(code, 0, "{out} {err}");
        let paths: Vec<_> = fs::read_dir(repo.0.join("validation/jin/demo")).unwrap().map(|entry| entry.unwrap().path()).collect();
        assert!(paths.iter().any(|path| path.extension().is_some_and(|ext| ext == "json") && path.file_stem().unwrap() != id.as_str()), "{paths:?}");
    } else {
        assert_eq!(check["changed"], serde_json::json!(["src/a.txt"]), "{out}");
        assert_eq!(check["changed_not_known"], false, "{out}");
    }
}

macro_rules! case {
    ($name:ident, $dirty:expr, $sidecar:expr) => {
        #[test]
        fn $name() { status_names_changed($dirty, $sidecar); }
    };
}

case!(store_digests, true, true);
case!(clean_commit, false, false);
case!(uncommitted_not_known, true, false);
