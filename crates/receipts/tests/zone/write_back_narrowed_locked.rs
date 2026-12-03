use std::{fs, time::Duration};

use receipts::{
    current_platform, key_of, open_store, seal_receipt, seal_receipt_built, standing_for_key, CheckRules, Narrowing,
    OutsideEntry, OutsideState, RunScope, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::support::receipt;

const BUILD: &str = "build-one";

#[test]
fn write_back_narrowed_locked_writes_only_admitted_receipts() {
    let rows = [
        // (case, A signed by BUILD, B is a later same-key receipt of another build, narrowing, answer); a B that is
        // not of another build is a later receipt of other code.
        ("defaults, unsigned", false, false, Narrowing::default(), false),
        ("defaults, signed", true, false, Narrowing::default(), true),
        ("a later same-key receipt of another build stands", true, true, Narrowing { build: Some(BUILD.into()), ..Default::default() }, false),
    ];
    for (case, signed, other_build, narrowing, answer) in rows {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let current = current_platform();
        let (plain, _, names) = receipt(RunScope::Whole, &current, 1, Verdict::Proven);
        let a = if signed { seal_receipt_built(plain.receipt, BUILD) } else { plain };
        store.publish(&a, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        let (plain_b, _, names) = receipt(RunScope::Whole, &current, 2, Verdict::Failed);
        let b = if other_build {
            seal_receipt_built(plain_b.receipt, "other-build")
        } else {
            let mut other = plain_b.receipt;
            other.code.before = "d1ff".into();
            other.code.after = "d1ff".into();
            seal_receipt(other)
        };
        store.publish(&b, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        let folder = repo.path().join("validation/jin/unit");
        let file = folder.join(format!("{}.json", a.receipt.id));
        assert!(!file.exists(), "{case}: A absent before write-back");
        assert!(folder.join(format!("{}.json", b.receipt.id)).exists(), "{case}: B present before write-back");

        let got = store.write_back_narrowed_locked(&a.receipt.id, &narrowing, Duration::from_millis(10), &mut |_| {});

        assert_eq!(got.unwrap(), answer, "{case}");
        assert_eq!(repo.path().join(".jin/lock").exists(), answer, "{case}: lock taken");
        assert_eq!(fs::read(&file).ok(), answer.then(|| a.text.clone().into_bytes()), "{case}: written");
        // An admitted write-back leaves one receipt for the check and platform, so B goes; a refused one leaves it.
        assert_eq!(folder.join(format!("{}.json", b.receipt.id)).exists(), !answer, "{case}: B remains unless replaced");
    }
}

#[test]
fn write_back_narrowed_locked_writes_only_a_receipt_under_the_asked_outside_state() {
    let lab = |digest: &str| {
        vec![OutsideEntry { entry: "../lab".into(), state: OutsideState::File { digest: digest.into() } }]
    };
    // Each row: case, the narrowing's outside state, whether a later receipt under "y" is present, answer.
    // The receipt to write was recorded under state "x".
    let rows = [
        ("another outside state", lab("y"), false, false),
        ("the same outside state", lab("x"), false, true),
        ("later receipt under another outside state", lab("x"), true, false),
    ];
    for (case, asked, later_other_state, answer) in rows {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (plain, _, names) = receipt(RunScope::Whole, &current_platform(), 1, Verdict::Proven);
        let mut recorded = plain.receipt;
        recorded.code.outside = lab("x");
        let a = seal_receipt_built(recorded, BUILD);
        store.publish(&a, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        let file = repo.path().join(format!("validation/jin/unit/{}.json", a.receipt.id));
        fs::remove_file(&file).unwrap();
        store.refresh().unwrap();
        let later_file = if later_other_state {
            let (plain, _, names) = receipt(RunScope::Whole, &current_platform(), 2, Verdict::Failed);
            let mut recorded = plain.receipt;
            recorded.code.outside = lab("y");
            let b = seal_receipt_built(recorded, "other-build");
            store.publish(&b, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
            Some(repo.path().join(format!("validation/jin/unit/{}.json", b.receipt.id)))
        } else {
            None
        };
        let narrowing = Narrowing { build: Some(BUILD.into()), outside: Some(asked), ..Default::default() };

        let got = store.write_back_narrowed_locked(&a.receipt.id, &narrowing, Duration::from_millis(10), &mut |_| {});

        assert_eq!(got.unwrap(), answer, "{case}");
        assert_eq!(fs::read(&file).ok(), answer.then(|| a.text.clone().into_bytes()), "{case}: written");
        if let Some(later_file) = later_file {
            assert!(later_file.exists(), "{case}: later receipt remains");
            let standing = standing_for_key(&store.receipts("unit"), &key_of(&a.receipt), &CheckRules::default(), &Narrowing::default());
            assert_eq!(standing.answer.map(|answer| answer.receipt.outcome.verdict), Some(Verdict::Failed), "{case}: status");
        }
    }
}

#[test]
fn write_back_narrowed_locked_leaves_one_receipt_for_the_check_and_platform() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let current = current_platform();
    let (plain_a, _, names) = receipt(RunScope::Whole, &current, 2, Verdict::Proven);
    let a = seal_receipt_built(plain_a.receipt, BUILD);
    let results = json!([{"name": "suite::one"}, {"name": "suite::two"}]);
    store.publish(&a, &names, RunScope::Whole, b"", &results).unwrap();

    let (plain_c, _, _) = receipt(RunScope::Whole, &current, 3, Verdict::Proven);
    let mut other_code = plain_c.receipt;
    other_code.code.before = "d1ff".into();
    other_code.code.after = "d1ff".into();
    let c = seal_receipt_built(other_code, BUILD);
    store.publish(&c, &names, RunScope::Whole, b"", &results).unwrap();

    let (plain_b, _, _) = receipt(RunScope::Whole, &current, 1, Verdict::Proven);
    let b = seal_receipt_built(plain_b.receipt, "other-build");
    let folder = repo.path().join("validation/jin/unit");
    let a_file = folder.join(format!("{}.json", a.receipt.id));
    let b_file = folder.join(format!("{}.json", b.receipt.id));
    let c_file = folder.join(format!("{}.json", c.receipt.id));
    fs::write(&b_file, &b.text).unwrap();
    store.refresh().unwrap();
    assert!(!a_file.exists());
    assert!(b_file.exists());
    assert!(c_file.exists());

    let narrowing = Narrowing { build: Some(BUILD.into()), ..Default::default() };
    let answer = store.write_back_narrowed_locked(&a.receipt.id, &narrowing, Duration::from_millis(10), &mut |_| {});

    assert!(answer.unwrap());
    assert_eq!(fs::read(&a_file).unwrap(), a.text.as_bytes());
    assert!(!c_file.exists(), "admitted receipt should be replaced");
    assert!(!b_file.exists(), "other build's receipt should be replaced");
    let json_files: Vec<_> = fs::read_dir(&folder).unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    assert_eq!(json_files, vec![a_file]);
}
