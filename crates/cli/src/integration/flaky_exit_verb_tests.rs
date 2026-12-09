use std::collections::BTreeSet;
use std::fs;

use receipts::{FailingTest, RunScope, Verdict};
use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use super::staged_fixture_log::staged_fixture_log;

type Case = (&'static str, &'static [&'static str], u8, bool, bool, bool);

#[test]
fn flaky_exit_verb_answers() {
    let cases: &[Case] = &[
        ("run", &["run"], 7, true, false, false),
        ("run_again", &["run"], 7, true, true, false),
        ("run_flaky_ok", &["run", "--flaky-ok"], 0, false, false, false),
        ("status", &["status"], 7, true, false, false),
        ("status_flaky_ok", &["status", "--flaky-ok"], 0, false, false, false),
        ("proven", &["proven", "HEAD"], 7, false, false, false),
        ("proven_flaky_ok", &["proven", "HEAD", "--flaky-ok"], 0, false, false, false),
        ("show", &["show", "demo"], 7, false, false, false),
        ("run_json", &["run", "--json"], 7, false, false, false),
        ("run_check_flaky_ok", &["run"], 0, false, false, true),
        ("status_check_flaky_ok", &["status"], 0, false, false, true),
    ];
    let mut failed = Vec::new();
    for &(name, args, expected, next, twice, check_ok) in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::fixture();
            let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
            let path = repo.0.join(format!("validation/jin/demo/{id}.json"));
            let mut receipt = receipts::read_receipt_file(&path).unwrap();
            fs::remove_file(path).unwrap();
            fs::remove_dir_all(repo.0.join(".jin")).unwrap();
            receipt.outcome.verdict = Verdict::Flaky;
            receipt.flaky = vec![FailingTest { name: "test_alpha".into(), place: String::new(), message: String::new() }];
            let sealed = receipts::seal_receipt_built(receipt, crate::build_id::this_build());
            let mut store = receipts::open_store(&repo.0).unwrap();
            let staged = staged_fixture_log(&store, b"log");
            store.publish_staged(
                &sealed, &["t_alpha".to_string()], RunScope::Whole, staged, &Default::default(),
            ).unwrap();
            repo.commit("flaky receipt");
            if check_ok {
                repo.write("jin.toml", &format!("{CHECK}flaky_ok = true\n"));
                repo.commit("count flaky");
            }
            let ids = || -> BTreeSet<_> {
                fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
                    .map(|entry| entry.unwrap().path())
                    .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
                    .collect()
            };
            let before = ids();
            let first = repo.run(args);
            let observed = if twice { repo.run(args) } else { first.clone() };
            assert_eq!(ids(), before, "{name}: receipt ids changed");
            assert_eq!(first.0, expected, "{name}: {} {}", first.1, first.2);
            assert_eq!(observed.0, expected, "{name}: {} {}", observed.1, observed.2);
            if next {
                assert_eq!(observed.1.lines().last(), Some("next: a test passed only when run again: see ccjin show demo; fix it, or count it with --flaky-ok"), "{name}: {}", observed.1);
            }
            if args.contains(&"--json") {
                let json: serde_json::Value = serde_json::from_str(&observed.1).unwrap();
                assert_eq!(json["checks"][0]["verdict"], "flaky", "{name}");
            }
        });
        eprintln!("{name}: {}", if result.is_ok() { "ok" } else { "FAILED" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
