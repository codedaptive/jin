use std::fs;

use super::publish_receipt::publish_receipt;
use super::run_verb_support_tests::invoke;
use super::scratch_repo::{Scratch, CHECK};
use super::shell_words::shell_words;
use super::staged_fixture_log::staged_fixture_log;
use crate::build_id::this_build;
use receipts::{RunScope, Verdict};

fn fixture(measure: bool, shared: bool, newest: bool, declared: bool) -> (Scratch, String) {
    let repo = Scratch::repo();
    let check = if measure {
        format!(
            "[[check]]\nid = \"demo\"\nkind = \"measure\"\nnumbers = {{ speed = {{}} }}\nrun = {:?}\n",
            shell_words("echo 'speed=100 ops'", "echo speed=100 ops")
        )
    } else if declared {
        CHECK.to_string()
    } else {
        format!("{CHECK}fresh = true\n")
    };
    repo.write("jin.toml", &check);
    repo.write("src/a.txt", "one\n");
    let id = publish_receipt(&repo.0, &check, Verdict::Proven, &[]);
    let path = repo.0.join(format!("validation/jin/demo/{id}.json"));
    let mut receipt: receipts::Receipt = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir_all(repo.0.join(".jin")).unwrap();
    let now = receipts::now_ms();
    if newest {
        let mut older = receipt.clone();
        older.platform = if receipts::current_platform() == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" }.to_string();
        older.outcome.verdict = Verdict::Failed;
        older.time.started_ms = now - 10_800_000;
        let sealed = receipts::seal_receipt_built(older, this_build());
        let mut store = receipts::open_store(&repo.0).unwrap();
        let staged = staged_fixture_log(&store, b"log");
        let published = store.publish_staged(
            &sealed, &["t_alpha".to_string()], RunScope::Whole, staged, &Default::default(),
        ).unwrap();
        assert!(published.shared);
    }
    receipt.platform = receipts::current_platform();
    receipt.time.started_ms = now - 7_200_000;
    let sealed = receipts::seal_receipt_built(receipt, this_build());
    let scope = if shared { RunScope::Whole } else { RunScope::NoCheckFile };
    let mut store = receipts::open_store(&repo.0).unwrap();
    let staged = staged_fixture_log(&store, b"log");
    let published = store.publish_staged(
        &sealed, &["t_alpha".to_string()], scope, staged, &Default::default(),
    ).unwrap();
    assert_eq!(published.shared, shared);
    repo.commit("fixture");
    (repo, sealed.receipt.id)
}

macro_rules! show_verb_fresh_cases {
    ($( $name:ident: $measure:expr, $shared:expr, $newest:expr, $view:ident; )*) => {
        $(
            #[test]
            fn $name() {
                let (repo, id) = fixture($measure, $shared, $newest, stringify!($view) == "declared");
                let home = Scratch::new();
                let (code, out, err) = match stringify!($view) {
                    "json" => invoke(&repo, &home, &["show", "demo", "--json"]),
                    "id" => invoke(&repo, &home, &["show", &id]),
                    _ => invoke(&repo, &home, &["show", "demo"]),
                };
                assert_eq!(err, "", "stderr: {err}");
                match stringify!($view) {
                    "id" => {
                        assert_eq!(code, 0, "{out}");
                        assert_eq!(out.lines().next(), Some(format!("receipt  {id}  in validation/jin/demo/").as_str()));
                        assert_eq!(out.lines().last(), Some(format!("next: the whole output: ccjin show {id} --log").as_str()));
                    }
                    "local" | "declared" => {
                        assert_eq!(code, 2, "{out}");
                        assert_eq!(out, "ccjin: nothing answers for demo: no receipt has that id, and no receipt answers for a check of that name on its code here\nnext: ccjin status names each check's receipt\n");
                    }
                    "json" => {
                        assert_eq!(code, 2, "{out}");
                        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
                        let age = value["age_seconds"].as_u64().unwrap();
                        assert!((7200..7260).contains(&age), "age: {age}; {out}");
                        assert_eq!(out, format!("{{\"verb\":\"show\",\"error\":\"nothing answers for demo\",\"fresh\":true,\"receipt\":\"{id}\",\"age_seconds\":{age},\"exit\":2,\"next\":\"newest receipt {id}, 2 h old: ccjin run demo\"}}\n"));
                    }
                    _ => {
                        assert_eq!(code, 2, "{out}");
                        assert_eq!(out, format!("ccjin: nothing answers for demo: a fresh check is always run; its receipt is a record with an age, not an answer\nnext: newest receipt {id}, 2 h old: ccjin run demo\n"));
                    }
                }
            }
        )*
    };
}

show_verb_fresh_cases! {
    show_verb_fresh_plain: false, true, false, plain;
    show_verb_fresh_json: false, true, false, json;
    show_verb_fresh_measure: true, true, false, plain;
    show_verb_fresh_store_only: false, false, false, local;
    show_verb_declared_store_only: false, false, false, declared;
    show_verb_fresh_by_id: false, true, false, id;
    show_verb_fresh_newest: false, true, true, plain;
}
