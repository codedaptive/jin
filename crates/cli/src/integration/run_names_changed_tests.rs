use std::fs;

use super::scratch_repo::Scratch;
use super::staged_fixture_log::staged_fixture_log;

const CHECK: &str = "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"git status\"\ncovers = [\"src/\"]\n";

fn run_names_changed(dirty: bool, sidecar: bool, legacy: bool, json: bool) {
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
    let mut receipt = receipts::read_receipt_file(&original).unwrap();
    assert_eq!(receipt.code.clean, Some(!dirty));
    let files = if receipt.code.files.is_empty() {
        let entries = vec![receipts::CoverEntry {
            path: "src/a.txt".into(),
            content: receipts::EntryContent::file(false, fs::read(repo.0.join("src/a.txt")).unwrap()),
        }];
        receipts::file_digests(&entries, &receipts::CoverRules::default())
    } else {
        receipt.code.files.clone()
    };
    if legacy {
        receipt.code.files = files.clone();
    }
    fs::remove_dir_all(repo.0.join(".jin")).unwrap();
    fs::remove_dir_all(repo.0.join("validation/jin/demo")).unwrap();
    let mut store = receipts::open_store(&repo.0).unwrap();
    let staged = staged_fixture_log(&store, b"fixture log");
    receipt.log = staged.log.clone();
    let names: Vec<String> = vec![];
    receipt.tests.list = receipts::test_list_hash(&names);
    if !legacy {
        receipt.code.files.clear();
    }
    let sealed = receipts::seal_receipt_built(receipt, crate::build_id::this_build());
    let id = sealed.receipt.id.clone();
    store.publish_staged(&sealed, &names, receipts::RunScope::Whole, staged, &serde_json::json!([])).unwrap();
    if sidecar {
        fs::create_dir_all(repo.0.join(".jin/digests")).unwrap();
        fs::write(repo.0.join(".jin/digests").join(format!("{id}.json")), serde_json::to_vec(&files).unwrap()).unwrap();
    }
    drop(store);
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
    let unknown = dirty && !sidecar && !legacy;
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
    ($name:ident, $dirty:expr, $sidecar:expr, $legacy:expr, $json:expr) => {
        #[test]
        fn $name() { run_names_changed($dirty, $sidecar, $legacy, $json); }
    };
}

case!(store_digests_json, true, true, false, true);
case!(store_digests_plain, true, true, false, false);
case!(clean_commit_json, false, false, false, true);
case!(clean_commit_plain, false, false, false, false);
case!(uncommitted_not_known_json, true, false, false, true);
case!(uncommitted_not_known_plain, true, false, false, false);
case!(earlier_receipt_files_json, true, false, true, true);
case!(earlier_receipt_files_plain, true, false, true, false);
