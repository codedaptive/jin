use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::publish_receipt::publish_receipt;
use super::run_verb_support_tests::{cargo_repo, invoke, invoke_in, json_member, shared_receipt, snapshot, word, FAILING};
use super::scratch_repo::{Scratch, CHECK};

macro_rules! store_only_run_case {
    ($name:ident, $args:expr, $json:expr, $check:expr, $folder:literal) => {
        #[test]
        fn $name() {
            let repo = Scratch::fixture();
            repo.write("jin.toml", $check);
            let id = publish_receipt(&repo.0, $check, receipts::Verdict::Proven, &[]);
            let file = format!("{}/{id}.json", $folder);
            std::fs::remove_file(repo.0.join(&file)).unwrap();
            let before = snapshot(&repo.0.join(".jin/receipts"));
            let (code, out, err) = repo.run($args);
            assert_eq!(code, 0, "{out} {err}");
            assert!(repo.0.join(&file).is_file(), "{out} {err}");
            assert_eq!(snapshot(&repo.0.join(".jin/receipts")), before);
            if $json {
                let value: serde_json::Value = serde_json::from_str(&out).unwrap();
                assert_eq!(value["checks"][0]["receipt"], id);
                assert_eq!(value["checks"][0]["receipt_file"], file);
                assert_eq!(value["checks"][0]["answered"], true);
            } else {
                let first = format!("demo  command  proven  1 test  receipt {id}, {}; nothing it covers has changed; not run again", receipts::current_platform());
                assert!(out.lines().any(|line| line == first), "{out}");
                assert!(out.lines().any(|line| line == format!("  receipt: {file}")), "{out}");
            }
        }
    };
}

store_only_run_case!(run_verb_store_only_plain, &["run"], false, CHECK, "validation/jin/demo");
store_only_run_case!(run_verb_store_only_json, &["run", "--json"], true, CHECK, "validation/jin/demo");
store_only_run_case!(
    run_verb_store_only_unit_json, &["run", "--json"], true,
    "[[check]]\nid = \"Unit\"\nkind = \"command\"\nrun = \"git status\"\n",
    "validation/jin/unit-4e545960f1bffc13"
);

#[test]
fn run_verb_ran_unit_json_reports_mapped_receipt_file() {
    let repo = Scratch::repo();
    repo.write("jin.toml", "[[check]]\nid = \"Unit\"\nkind = \"command\"\nrun = \"git status\"\n");
    repo.write("src/a.txt", "one\n");
    repo.add("jin.toml");
    repo.add("src/a.txt");
    let (code, out, err) = repo.run(&["run", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["checks"][0]["answered"], false);
    let id = value["checks"][0]["receipt"].as_str().unwrap();
    let file = format!("validation/jin/unit-4e545960f1bffc13/{id}.json");
    assert_eq!(value["checks"][0]["receipt_file"], file);
    assert!(repo.0.join(&file).is_file(), "{out}");
}

#[test]
fn run_verb_cached_failure_does_not_write_and_reports_savings() {
    let repo = cargo_repo(FAILING);
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 1, "{out} {err}");
    let receipt = shared_receipt(&repo);
    let before = kept(&repo);
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 1, "{out} {err}");
    assert!(word(&out, &receipt.id), "{out}");
    assert_eq!(kept(&repo), before);
    let (code, out, err) = invoke_in(&repo, &home, &["run", "--json"], Some("s"));
    assert_eq!(code, 1, "{out} {err}");
    assert!(out.contains("\"saved\":{"), "{out}");
    assert!(json_member(&out, "runs", 1), "{out}");
    assert!(json_member(&out, "baseline_chars", receipt.log.chars), "{out}");
}

type Files = BTreeMap<PathBuf, (Vec<u8>, SystemTime)>;

// What a cached answer must leave as it was (s20:580, acceptance item 2): the files git does not ignore (the tracked
// ones among them), validation/jin/ and the store. Every answer asks each tool its version (s6:157, s8:247), which is
// not a run, and cargo may write into its own home as it answers; the check's CARGO_HOME is ignored, so the snapshot
// leaves it out. The store's index is compared without its build time: loading the store saves a rebuilt index
// where a file has no stamp (Windows) or a stamp is racy, with every entry as it was and only that time new.
fn kept(repo: &Scratch) -> (Files, Files, Files) {
    let listed = repo.git(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"]);
    assert_eq!(listed.code, Some(0), "{}", String::from_utf8_lossy(&listed.stderr));
    let mut files = Files::new();
    for name in listed.stdout.split(|byte| *byte == 0).filter(|name| !name.is_empty()) {
        let path = repo.0.join(std::str::from_utf8(name).unwrap());
        files.insert(path.clone(), (fs::read(&path).unwrap(), fs::metadata(&path).unwrap().modified().unwrap()));
    }
    assert!(!files.is_empty());
    let mut store = snapshot(&repo.0.join(".jin"));
    if let Some((bytes, modified)) = store.get_mut(Path::new("index.json")) {
        let mut index: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        index.as_object_mut().unwrap().remove("built_at_ns");
        *bytes = serde_json::to_vec(&index).unwrap();
        *modified = SystemTime::UNIX_EPOCH;
    }
    (files, snapshot(&repo.0.join("validation/jin")), store)
}

// An answer from the directory does not wait for the run lock; integration uses the real lock and store.
#[test]
fn run_verb_answer_does_not_wait_for_a_held_folder_lock() {
    let repo = Scratch::fixture();
    let home = Scratch::new();
    repo.write(".gitignore", "/.jin/\n");
    let id = publish_receipt(&repo.0, CHECK, receipts::Verdict::Proven, &[]);
    let held = receipts::acquire_lock(&receipts::open_store(&repo.0).unwrap().lock_path(), Duration::from_secs(60), &mut |_| {}).unwrap();
    let result = std::thread::scope(|scope| {
        let (sender, receiver) = std::sync::mpsc::channel();
        let repo = &repo;
        let home = &home;
        scope.spawn(move || {
            let _ = sender.send(invoke(repo, home, &["run"]));
        });
        let result = receiver.recv_timeout(Duration::from_secs(30));
        drop(held);
        result
    });
    assert!(result.is_ok(), "the receipt answer waited for the folder lock: {result:?}");
    let (code, out, err) = result.unwrap();
    assert_eq!(code, 0, "{out} {err}");
    assert!(word(&out, &id), "{out}");
}

#[test]
fn run_verb_proven_reads_the_requested_commit() {
    let repo = Scratch::fixture();
    let home = Scratch::new();
    let id = publish_receipt(&repo.0, CHECK, receipts::Verdict::Proven, &[]);
    repo.commit("passing receipt");
    repo.write("src/a.txt", "two\n");
    repo.commit("changed covered file");
    let (code, out, err) = invoke(&repo, &home, &["proven", "HEAD~1"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(word(&out, &id), "{out}");
    let (code, out, err) = invoke(&repo, &home, &["proven", "HEAD"]);
    assert_eq!(code, 6, "{out} {err}");
}
