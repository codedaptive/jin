use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{seal_full_receipt, FullReceipt, Number, Repeated, ReproducesPart, RunScope, Verdict};
use crate::scrub::{scrub_full_receipt, ScrubContext};

use super::{open_store, publish_fixture};

#[test]
fn full_receipt_reads_shared_and_store_only_receipts_by_id() {
    let rows = [
        ("shared receipt reference", Some((RunScope::Whole, Repeated::Receipt("0123456789abcdef".into())))),
        (
            "store-only claim",
            Some((
                RunScope::Failed,
                Repeated::Claim(Number { name: "latency".into(), value: 12.5, unit: "ms".into() }),
            )),
        ),
        ("unknown id", None),
    ];
    for (case, input) in rows {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let Some((scope, repeats)) = input else {
            assert_eq!(store.full_receipt("fedcba9876543210"), None, "{case}");
            continue;
        };
        let (base, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
        let full = FullReceipt {
            receipt: base.receipt,
            numbers: vec![
                Number { name: "latency".into(), value: 12.5, unit: "ms".into() },
                Number { name: "rss".into(), value: 300.0, unit: "MiB".into() },
            ],
            reproduces: Some(ReproducesPart { repeats, tolerance: 0.1, agreed: true }),
            replaces: vec![],
            settles: vec![],
            skipped_tests: vec!["t::slow".into()],
            not_counted: false,
        };
        let mut expected = full.clone();
        let ctx = ScrubContext { repo_root: repo.path().into(), host_name: "buildbox".into(), env_values: vec![] };
        let sealed = seal_full_receipt(scrub_full_receipt(full, &ctx)).unwrap();
        let (sealed, _) = publish_fixture(&mut store, &sealed, &names, scope, b"", &json!({})).unwrap();
        expected.receipt.id = sealed.receipt.id.clone();
        expected.receipt.log = sealed.receipt.log.clone();
        let id = &sealed.receipt.id;
        let shared = repo.path().join(format!("validation/jin/unit/{id}.json"));
        let local = repo.path().join(format!(".jin/receipts/unit/{id}.json"));
        assert!(local.exists(), "{case}: store copy");
        assert_eq!(shared.exists(), scope == RunScope::Whole, "{case}: shared copy");
        if scope == RunScope::Whole {
            fs::remove_file(local).unwrap();
        }
        assert_eq!(store.full_receipt(id), Some(expected), "{case}");
    }
}
