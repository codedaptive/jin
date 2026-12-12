use std::fs;

use super::scratch_repo::Scratch;

const CHECK: &str = "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"git status\"\ncovers = [\"src/\"]\n";

fn run_names_changed(dirty: bool, sidecar: bool, json: bool) {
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
    let args: &[&str] = if json { &["run", "--json"] } else { &["run"] };
    let (code, out, err) = repo.run(args);
    assert_eq!(code, 0, "{out} {err}");
    let paths: Vec<_> = fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
        .map(|entry| entry.unwrap().path()).collect();
    assert!(paths.iter().any(|path| path.extension().is_some_and(|ext| ext == "json") && path.file_stem().unwrap() != id.as_str()), "{paths:?}");
    let unknown = dirty && !sidecar;
    if json {
        let report: serde_json::Value = serde_json::from_str(&out).unwrap();
        let check = &report["checks"][0];
        assert_eq!(check["verdict"], "proven", "{out}");
        assert_eq!(check["answered"], false, "{out}");
        assert_eq!(check["reason"], serde_json::Value::Null, "{out}");
        assert_eq!(check["changed"], if unknown { serde_json::json!([]) } else { serde_json::json!(["src/a.txt"]) }, "{out}");
        assert_eq!(check["changed_not_known"], unknown, "{out}");
    } else {
        let expected = if unknown {
            format!("the covered code changed since receipt {id} (proven); which files is not known here")
        } else {
            format!("src/a.txt changed since receipt {id} (proven)")
        };
        assert!(out.lines().any(|line| line.starts_with("demo  command  proven") && line.contains(&expected)), "{out}");
        assert!(!out.contains("runs the check again"), "{out}");
    }
}

macro_rules! case {
    ($name:ident, $dirty:expr, $sidecar:expr, $json:expr) => {
        #[test]
        fn $name() { run_names_changed($dirty, $sidecar, $json); }
    };
}

case!(store_digests_json, true, true, true);
case!(store_digests_plain, true, true, false);
case!(clean_commit_json, false, false, true);
case!(clean_commit_plain, false, false, false);
case!(uncommitted_not_known_json, true, false, true);
case!(uncommitted_not_known_plain, true, false, false);
