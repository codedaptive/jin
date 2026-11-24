use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use receipts::{current_platform, open_store, seal_receipt, seal_receipt_built, Narrowing, Reach, ReceiptKey, RunScope, Verdict};
use crate::support::receipt;

const BASE: &str = "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0";
const BUILD: &str = "build-one";

#[test]
fn write_back_reach_narrowed_locked_leaves_one_receipt_for_the_check_and_platform() {
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    let right_build = || Narrowing { build: Some(BUILD.into()), ..Default::default() };
    let signed = || Narrowing { require_signature: true, ..Default::default() };
    // Each row: case, narrowing, whether the carried base is signed, and answer. The reach receipt is
    // signed by BUILD; a signed base is signed by another build, which is enough because its build is not compared.
    // An admitted write replaces the unsigned receipt of other code; a refused write leaves it untouched.
    let rows = [
        ("defaults", Narrowing::default(), false, true),
        ("right build", right_build(), true, true),
        ("right build, unsigned base", right_build(), false, false),
        ("wrong build", Narrowing { build: Some("build-two".into()), ..Default::default() }, true, false),
        ("require_signature, signed base", signed(), true, true),
        ("require_signature, unsigned base", signed(), false, false),
    ];
    for (case, narrowing, signed_base, answer) in rows {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let current = current_platform();
        let (plain, _, names) = receipt(RunScope::Whole, &current, 2, Verdict::Proven);
        let mut plain = plain.receipt;
        plain.check.definition_hash = key.definition.clone();
        plain.code.before = key.code.clone();
        plain.code.after = key.code.clone();
        let base = if signed_base { seal_receipt_built(plain.clone(), "base-build").receipt } else { seal_receipt(plain.clone()).receipt };
        plain.selection = "reach".into();
        plain.reach = Some(Reach {
            base: BASE.into(),
            tests: vec!["tests/a.rs".into()],
            base_receipt: serde_json::to_value(&base).unwrap(),
        });
        let reach = seal_receipt_built(plain, BUILD);
        store.publish(&reach, &names, RunScope::Reach, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        // A receipt of other code on the platform replaces it in the directory, leaving it in the store only.
        let (other, _, names) = receipt(RunScope::Whole, &current, 3, Verdict::Proven);
        let mut receipt = other.receipt;
        receipt.code.before = "d1ff".into();
        receipt.code.after = "d1ff".into();
        let other = seal_receipt(receipt);
        let other_file = repo.path().join(format!("validation/tensile/unit/{}.json", other.receipt.id));
        store.publish(&other, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        let file = repo.path().join(format!("validation/tensile/unit/{}.json", reach.receipt.id));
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
        assert_eq!(repo.path().join(".tensile/lock").exists(), answer, "{case}: lock taken");
        assert_eq!(file.exists(), answer, "{case}: written");
        assert_eq!(other_file.exists(), !answer, "{case}: other replaced only when written");
        if answer {
            let json_files: Vec<_> = std::fs::read_dir(repo.path().join("validation/tensile/unit")).unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "json"))
                .collect();
            assert_eq!(json_files, vec![file], "{case}: only reach receipt remains");
        }
    }
}
