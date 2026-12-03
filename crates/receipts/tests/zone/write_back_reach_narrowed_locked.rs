use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use receipts::{current_platform, open_store, seal_receipt, seal_receipt_built, Narrowing, OutsideEntry, OutsideState, Reach, ReceiptKey, RunScope, Verdict};
use crate::support::receipt;

const BASE: &str = "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0";
const BUILD: &str = "build-one";

#[test]
fn an_only_receipt_scoped_reach_is_not_written_back_with_narrowing() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    let (plain, _, names) = receipt(RunScope::Whole, &current_platform(), 2, Verdict::Proven);
    let mut plain = plain.receipt;
    plain.check.definition_hash = key.definition.clone();
    plain.code.before = key.code.clone();
    plain.code.after = key.code.clone();
    let base = seal_receipt_built(plain.clone(), "base-build").receipt;
    plain.selection = "reach".into();
    plain.reach = Some(Reach {
        base: BASE.into(),
        tests: vec!["tests/a.rs".into()],
        base_receipt: serde_json::to_value(&base).unwrap(),
    });
    plain.only = Some(vec!["suite::one".into()]);
    let reach = seal_receipt_built(plain, BUILD);
    let id = &reach.receipt.id;
    store.publish(&reach, &names, RunScope::Reach, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
    assert_eq!(store.receipt(id).unwrap().scope, RunScope::Only);

    std::fs::write(repo.path().join(format!(".jin/receipts/unit/{id}.scope")), "\"reach\"").unwrap();
    std::fs::remove_file(repo.path().join(".jin/index.json")).unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let stored = store.receipt(id).unwrap();
    assert_eq!((stored.scope, stored.in_directory), (RunScope::Reach, false));

    assert!(!store.write_back_reach_narrowed_locked(
        id, BASE, &key, &Narrowing::default(), Duration::from_millis(10), &mut |_| {},
    ).unwrap());
    assert!(!repo.path().join(".jin/lock").exists());
    assert!(!repo.path().join(format!("validation/jin/unit/{id}.json")).exists());
}

#[test]
fn write_back_reach_narrowed_locked_leaves_one_receipt_for_the_check_and_platform() {
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    let right_build = || Narrowing { build: Some(BUILD.into()), ..Default::default() };
    let lab = |digest: &str| vec![OutsideEntry { entry: "../lab".into(), state: OutsideState::File { digest: digest.into() } }];
    // Each row: case, narrowing, whether the base is signed, whether the later receipt has the same key, answer.
    // The reach receipt is signed by BUILD; a signed base may be signed by another build.
    let rows = [
        ("defaults, unsigned base", Narrowing::default(), false, false, false),
        ("defaults, signed base", Narrowing::default(), true, false, true),
        ("right build", right_build(), true, false, true),
        ("right build, unsigned base", right_build(), false, false, false),
        ("wrong build", Narrowing { build: Some("build-two".into()), ..Default::default() }, true, false, false),
        ("another outside state", Narrowing { build: Some(BUILD.into()), outside: Some(lab("y")), ..Default::default() }, true, false, false),
        ("the same outside state", Narrowing { build: Some(BUILD.into()), outside: Some(lab("x")), ..Default::default() }, true, false, true),
        ("later receipt under another outside state", Narrowing { build: Some(BUILD.into()), outside: Some(lab("x")), ..Default::default() }, true, true, false),
    ];
    for (case, narrowing, signed_base, later_same_key, answer) in rows {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let current = current_platform();
        let (plain, _, names) = receipt(RunScope::Whole, &current, 2, Verdict::Proven);
        let mut plain = plain.receipt;
        plain.check.definition_hash = key.definition.clone();
        plain.code.before = key.code.clone();
        plain.code.after = key.code.clone();
        plain.code.outside = lab("x");
        let base = if signed_base { seal_receipt_built(plain.clone(), "base-build").receipt } else { seal_receipt(plain.clone()).receipt };
        plain.selection = "reach".into();
        plain.reach = Some(Reach {
            base: BASE.into(),
            tests: vec!["tests/a.rs".into()],
            base_receipt: serde_json::to_value(&base).unwrap(),
        });
        let reach = seal_receipt_built(plain, BUILD);
        store.publish(&reach, &names, RunScope::Reach, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        // Publishing another receipt leaves the reach receipt in the store only.
        let (other, _, names) = receipt(RunScope::Whole, &current, 3, Verdict::Proven);
        let mut receipt = other.receipt;
        if later_same_key {
            receipt.check.definition_hash = key.definition.clone();
            receipt.code.before = key.code.clone();
            receipt.code.after = key.code.clone();
            receipt.code.outside = lab("y");
        } else {
            receipt.code.before = "d1ff".into();
            receipt.code.after = "d1ff".into();
        }
        let other = seal_receipt(receipt);
        let other_file = repo.path().join(format!("validation/jin/unit/{}.json", other.receipt.id));
        store.publish(&other, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        let file = repo.path().join(format!("validation/jin/unit/{}.json", reach.receipt.id));
        assert!(!file.exists(), "{case}: setup");
        assert!(other_file.exists(), "{case}: setup, other published");

        let got = store.write_back_reach_narrowed_locked(
            &reach.receipt.id,
            BASE,
            &key,
            &narrowing,
            Duration::from_millis(10),
            &mut |_| {},
        );

        assert_eq!(got.unwrap(), answer, "{case}");
        assert_eq!(repo.path().join(".jin/lock").exists(), answer, "{case}: lock taken");
        assert_eq!(file.exists(), answer, "{case}: written");
        assert_eq!(other_file.exists(), !answer, "{case}: other replaced only when written");
        if answer {
            let json_files: Vec<_> = std::fs::read_dir(repo.path().join("validation/jin/unit")).unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "json"))
                .collect();
            assert_eq!(json_files, vec![file], "{case}: only reach receipt remains");
        }
    }
}
