use std::fs;

use crate::build_id::this_build;
use receipts::{FailingTest, Verdict};

use super::publish_receipt::publish_receipt;
use super::run_verb_support_tests::invoke;
use super::scratch_repo::{Scratch, CHECK};

fn fixture() -> (Scratch, String, String, String) {
    let repo = Scratch::fixture();
    let check_text = format!("{CHECK}fresh = true\n");
    repo.write("jin.toml", &check_text);
    repo.write(".gitignore", "/.jin/\n");
    repo.commit("fresh check");

    let id = publish_receipt(&repo.0, &check_text, Verdict::Proven, &[]);
    let dir = repo.0.join("validation/jin/demo");
    let path = dir.join(format!("{id}.json"));
    let mut receipt = receipts::read_receipt_file(&path).unwrap();
    let files = [checks::CheckFile {
        path: "jin.toml".into(),
        text: fs::read_to_string(repo.0.join("jin.toml")).unwrap(),
    }];
    let check = checks::read_checks(&files, &|_| true).checks.remove(0);
    assert_eq!(receipt.check.definition_hash, receipts::check_definition_hash_with_index(&check, &checks::CheckIndex::new(&files)));
    fs::remove_file(path).unwrap();
    fs::remove_dir_all(repo.0.join(".jin")).unwrap();

    receipt.time.started_ms = receipts::now_ms() - 7_200_001;
    let platform = receipt.platform.clone();
    let older = receipts::seal_receipt_built(receipt.clone(), this_build());
    fs::write(dir.join(format!("{}.json", older.receipt.id)), &older.text).unwrap();
    receipt.time.started_ms += 1;
    receipt.outcome.verdict = Verdict::Failed;
    receipt.outcome.exit_code = Some(1);
    receipt.tests.passed = 0;
    receipt.tests.failed = 1;
    receipt.tests.failures.push(FailingTest { name: "t_alpha".into(), place: String::new(), message: String::new() });
    let newer = receipts::seal_receipt_built(receipt, this_build());
    fs::write(dir.join(format!("{}.json", newer.receipt.id)), &newer.text).unwrap();
    (repo, older.receipt.id, newer.receipt.id, platform)
}

macro_rules! fresh_dispute_cases {
    ($( $name:ident: $json:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let (repo, older, newer, platform) = fixture();
                let home = Scratch::new();
                let args: &[&str] = if $json { &["show", "demo", "--json"] } else { &["show", "demo"] };
                let (code, out, err) = invoke(&repo, &home, args);
                assert_eq!(code, 2, "{out} {err}");
                assert_eq!(err, "");
                let dispute = format!("receipts {older} (proven, {platform}), {newer} (failed, {platform}) disagree on this code");
                if $json {
                    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
                    let age = value["age_seconds"].as_u64().unwrap();
                    assert!((7200..7260).contains(&age), "age: {age}; {out}");
                    assert_eq!(out, format!("{{\"verb\":\"show\",\"error\":\"nothing answers for demo\",\"fresh\":true,\"receipt\":\"{newer}\",\"age_seconds\":{age},\"disputed\":true,\"disputed_tests\":[\"t_alpha\"],\"dispute\":\"{dispute}\",\"exit\":2,\"next\":\"newest receipt {newer}, 2 h old: ccjin run demo\"}}\n"));
                } else {
                    assert_eq!(out, format!("ccjin: nothing answers for demo: a fresh check is always run; its receipt is a record with an age, not an answer\ndisputed: t_alpha passed and failed on this code  {dispute}\nnext: newest receipt {newer}, 2 h old: ccjin run demo\n"));
                }
            }
        )*
    };
}

fresh_dispute_cases! {
    show_fresh_dispute_plain: false;
    show_fresh_dispute_json: true;
}
