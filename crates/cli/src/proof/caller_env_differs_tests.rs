use std::collections::BTreeMap;

use receipts::{CheckPart, CodePart, Outcome, Receipt, ReceiptKey, RunScope, StoredReceipt, TimePart};

use super::caller_env_differs::caller_env_differs;

type Values = BTreeMap<String, Option<String>>;
type Row<'a> = (&'a str, Vec<StoredReceipt>, Option<Values>, Option<(&'a str, Vec<&'a str>)>);

fn values(pairs: &[(&str, Option<&str>)]) -> Values {
    pairs.iter().map(|(name, hash)| (name.to_string(), hash.map(str::to_string))).collect()
}

fn stored(id: &str, started_ms: u64, platform: &str, before: &str, scope: RunScope, recorded: Values) -> StoredReceipt {
    stored_as(receipts::Verdict::Proven, id, started_ms, platform, before, scope, recorded)
}

#[allow(clippy::needless_update)]
fn stored_as(
    verdict: receipts::Verdict,
    id: &str,
    started_ms: u64,
    platform: &str,
    before: &str,
    scope: RunScope,
    recorded: Values,
) -> StoredReceipt {
    let receipt = Receipt {
        id: id.into(),
        check: CheckPart { id: "demo".into(), definition_hash: "d1".into(), ..Default::default() },
        code: CodePart { before: before.into(), caller_env: recorded, ..Default::default() },
        platform: platform.into(),
        outcome: Outcome { verdict, reason: String::new(), exit_code: Some(0) },
        time: TimePart {
            started_ms,
            wall_seconds: 1.0,
            cpu_seconds: 1.0,
            build_seconds: None,
            load: None,
            ..Default::default()
        },
        ..Default::default()
    };
    StoredReceipt { receipt, scope, in_directory: true }
}

#[test]
fn caller_env_differs_names_what_differs_from_the_newest_receipt_of_the_key_here() {
    let key = ReceiptKey { code: "c0de".into(), definition: "d1".into() };
    let a = || values(&[("MODEL_DIR", Some("ea6c0f25f505d654"))]);
    let b = || values(&[("MODEL_DIR", Some("1111111111111111"))]);
    let here = "macos-aarch64";
    let whole = |id: &str, ms: u64, recorded: Values| stored(id, ms, here, "c0de", RunScope::Whole, recorded);
    let rows: Vec<Row> = vec![
        ("not asked", vec![whole("r1", 1, a())], None, None),
        ("no receipt", vec![], Some(b()), None),
        ("same values", vec![whole("r1", 1, a())], Some(a()), None),
        ("a value changed", vec![whole("r1", 1, a())], Some(b()), Some(("r1", vec!["MODEL_DIR"]))),
        ("newest governs over an older match", vec![whole("r1", 1, b()), whole("r2", 2, a())], Some(b()),
            Some(("r2", vec!["MODEL_DIR"]))),
        ("newest matches over an older mismatch", vec![whole("r1", 1, a()), whole("r2", 2, b())], Some(b()), None),
        ("equal start, larger id is newest", vec![whole("r2", 1, a()), whole("r1", 1, b())], Some(b()),
            Some(("r2", vec!["MODEL_DIR"]))),
        ("set where unset", vec![whole("r1", 1, values(&[("MODEL_DIR", None)]))], Some(a()),
            Some(("r1", vec!["MODEL_DIR"]))),
        ("named where none was recorded", vec![whole("r1", 1, Values::new())], Some(values(&[("MODEL_DIR", None)])),
            Some(("r1", vec!["MODEL_DIR"]))),
        ("names sorted", vec![whole("r1", 1, values(&[("Z_DIR", Some("a")), ("A_DIR", Some("a"))]))],
            Some(values(&[("Z_DIR", Some("b")), ("A_DIR", Some("b"))])), Some(("r1", vec!["A_DIR", "Z_DIR"]))),
        ("another platform's newer receipt passed over",
            vec![whole("r1", 1, a()), stored("r2", 2, "linux-x86_64", "c0de", RunScope::Whole, b())], Some(a()), None),
        ("another key's newer receipt passed over",
            vec![whole("r1", 1, a()), stored("r2", 2, here, "0ther", RunScope::Whole, b())], Some(a()), None),
        ("a --failed run's newer receipt passed over",
            vec![whole("r1", 1, a()), stored("r2", 2, here, "c0de", RunScope::Failed, b())], Some(a()), None),
        ("a newer no-tests receipt governs over an older proven mismatch",
            vec![whole("r1", 1, a()), stored_as(receipts::Verdict::NoTests, "r2", 2, here, "c0de", RunScope::Whole, b())],
            Some(b()), None),
        ("a no-check-file run counts",
            vec![stored("r1", 1, here, "c0de", RunScope::NoCheckFile, a())], Some(b()), Some(("r1", vec!["MODEL_DIR"]))),
    ];
    for (case, candidates, asked, expected) in rows {
        let got = caller_env_differs(&candidates, &key, here, asked.as_ref());
        let expected = expected.map(|(id, names)| (id.to_string(), names.into_iter().map(String::from).collect()));
        assert_eq!(got, expected, "{case}");
    }
}
