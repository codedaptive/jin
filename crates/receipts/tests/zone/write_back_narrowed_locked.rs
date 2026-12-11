use std::{fs, time::Duration};

use receipts::{
    current_platform, key_of, open_store, seal_receipt, seal_receipt_built, standing_for_key, CheckRules, Narrowing,
    OutsideEntry, OutsideState, RunScope, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;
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
        let (a, _) = publish_fixture(&mut store, &a, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        let (plain_b, _, names) = receipt(RunScope::Whole, &current, 2, Verdict::Failed);
        let b = if other_build {
            seal_receipt_built(plain_b.receipt, "other-build")
        } else {
            let mut other = plain_b.receipt;
            other.code.before = "d1ff".into();
            other.code.after = "d1ff".into();
            seal_receipt(other)
        };
        let (b, _) = publish_fixture(&mut store, &b, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        let folder = repo.path().join("validation/jin/unit");
        let file = folder.join(format!("{}.json", a.receipt.id));
        if other_build {
            fs::remove_file(&file).unwrap();
            store.refresh().unwrap();
        }
        assert!(!file.exists(), "{case}: A absent before write-back");
        assert!(folder.join(format!("{}.json", b.receipt.id)).exists(), "{case}: B present before write-back");

        let got = store.write_back_narrowed_locked_parallel(&a.receipt.id, &narrowing, false, Duration::from_millis(10), &mut |_| {});

        assert_eq!(got.unwrap(), answer, "{case}");
        assert_eq!(repo.path().join(".jin/lock").exists(), answer, "{case}: lock taken");
        assert_eq!(fs::read(&file).ok(), answer.then(|| a.text.clone().into_bytes()), "{case}: written");
        assert!(folder.join(format!("{}.json", b.receipt.id)).exists(), "{case}: newer B remains");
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
        let (a, _) = publish_fixture(&mut store, &a, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
        let file = repo.path().join(format!("validation/jin/unit/{}.json", a.receipt.id));
        fs::remove_file(&file).unwrap();
        store.refresh().unwrap();
        let later_file = if later_other_state {
            let (plain, _, names) = receipt(RunScope::Whole, &current_platform(), 2, Verdict::Failed);
            let mut recorded = plain.receipt;
            recorded.code.outside = lab("y");
            let b = seal_receipt_built(recorded, "other-build");
            let (b, _) = publish_fixture(&mut store, &b, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
            Some(repo.path().join(format!("validation/jin/unit/{}.json", b.receipt.id)))
        } else {
            None
        };
        let narrowing = Narrowing { build: Some(BUILD.into()), outside: Some(asked), ..Default::default() };

        let got = store.write_back_narrowed_locked_parallel(&a.receipt.id, &narrowing, false, Duration::from_millis(10), &mut |_| {});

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
fn write_back_narrowed_locked_writes_a_receipt_when_the_index_cannot_be_saved() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (plain, _, names) = receipt(RunScope::Whole, &current_platform(), 1, Verdict::Proven);
    let a = seal_receipt_built(plain.receipt, BUILD);
    let (a, _) = publish_fixture(&mut store, &a, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
    // A later receipt of other code takes A's place in the directory (share_receipt removes A), as in the
    // "defaults, signed" row of `write_back_narrowed_locked_writes_only_admitted_receipts`.
    let (plain_b, _, names) = receipt(RunScope::Whole, &current_platform(), 2, Verdict::Failed);
    let mut other = plain_b.receipt;
    other.code.before = "d1ff".into();
    other.code.after = "d1ff".into();
    let (b, _) = publish_fixture(&mut store, &seal_receipt(other), &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
    let file = repo.path().join(format!("validation/jin/unit/{}.json", a.receipt.id));
    assert!(!file.exists(), "A absent before write-back");
    let index_file = repo.path().join(".jin/index.json");
    fs::remove_file(&index_file).unwrap();
    fs::create_dir(&index_file).unwrap();

    let got = store.write_back_narrowed_locked_parallel(&a.receipt.id, &Narrowing::default(), false, Duration::from_millis(10), &mut |_| {});

    assert!(got.unwrap());
    assert_eq!(fs::read(&file).ok(), Some(a.text.clone().into_bytes()));
    assert!(repo.path().join(format!("validation/jin/unit/{}.json", b.receipt.id)).exists(), "B remains after a failed save");
    assert!(index_file.is_dir());
}
