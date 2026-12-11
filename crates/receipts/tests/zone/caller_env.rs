use std::collections::BTreeMap;

use receipts::{
    answer_on_platform, caller_env_hash, current_platform, key_of, narrowed_candidates, open_store,
    seal_receipt_built, standing_for_key, CheckRules, Here, Narrowing, RunScope, Verdict,
};
use serde_json::json;
use tempfile::tempdir;

use crate::store::publish_fixture;
use crate::support::receipt;

#[test]
fn caller_env_narrows_run_answers() {
    let env = |values: &[(&str, Option<&[u8]>)]| {
        values.iter().map(|(name, value)| ((*name).into(), caller_env_hash(*value))).collect::<BTreeMap<_, _>>()
    };
    let a = env(&[("MODEL_DIR", Some(b"abc"))]);
    let b = env(&[("MODEL_DIR", Some(b"/models/b"))]);
    let unset = env(&[("MODEL_DIR", None)]);
    let rows = [
        ("matching values answer", BTreeMap::from([("MODEL_DIR".into(), Some("ba7816bf8f01cfea".into()))]), Some(a.clone()), None, Some(1_000)),
        ("value changed", a.clone(), Some(b.clone()), None, None),
        ("unset to set", unset.clone(), Some(a.clone()), None, None),
        ("set to unset", a.clone(), Some(unset), None, None),
        ("newly named", BTreeMap::new(), Some(a.clone()), None, None),
        ("name dropped", env(&[("MODEL_DIR", Some(b"abc".as_slice())), ("DATA_DIR", Some(b"/data".as_slice()))]), Some(a.clone()), None, None),
        ("newer other values shadow", a.clone(), Some(a), Some(b.clone()), None),
        ("not asked admits differing values", b, None, None, Some(1_000)),
    ];
    for (case, recorded, asked, newer_env, expected_started_ms) in rows {
        let repo = tempdir().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let platform = current_platform();
        let (plain, _, names) = receipt(RunScope::Whole, &platform, 1_000, Verdict::Proven);
        let mut older = plain.receipt;
        older.code.caller_env = recorded;
        let key = key_of(&older);
        let older = seal_receipt_built(older, "build-one");
        let results = json!([{"name": "suite::one"}, {"name": "suite::two"}]);
        publish_fixture(&mut store, &older, &names, RunScope::Whole, b"", &results).unwrap();
        if let Some(newer_env) = newer_env {
            let (plain, _, names) = receipt(RunScope::Whole, &platform, 2_000, Verdict::Proven);
            let mut newer = plain.receipt;
            newer.code.caller_env = newer_env;
            let newer = seal_receipt_built(newer, "build-one");
            publish_fixture(&mut store, &newer, &names, RunScope::Whole, b"", &results).unwrap();
        }
        let narrowing = Narrowing { build: Some("build-one".into()), caller_env: asked, ..Default::default() };
        let candidates = narrowed_candidates(&store.receipts("unit"), &narrowing);
        let answer = answer_on_platform(&candidates, &key, &CheckRules::default(), &platform);
        assert_eq!(answer.answer.map(|answer| answer.receipt.time.started_ms), expected_started_ms, "{case}");
    }
}

#[test]
fn caller_env_on_other_named_platform_stands_as_recorded_under_here() {
    let repo = tempdir().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let here = "macos-arm64";
    let other = "linux-x86_64";
    let asked = BTreeMap::from([("MODEL_DIR".into(), caller_env_hash(Some(b"/models/a")))]);
    let recorded_other = BTreeMap::from([("MODEL_DIR".into(), caller_env_hash(Some(b"/models/b")))]);
    let results = json!([{"name": "suite::one"}, {"name": "suite::two"}]);
    let (plain, _, names) = receipt(RunScope::Whole, here, 1_000, Verdict::Proven);
    let mut local = plain.receipt;
    local.code.caller_env = asked.clone();
    let key = key_of(&local);
    let local = seal_receipt_built(local, "build-one");
    publish_fixture(&mut store, &local, &names, RunScope::Whole, b"", &results).unwrap();
    let (plain, _, names) = receipt(RunScope::Whole, other, 2_000, Verdict::Proven);
    let mut remote = plain.receipt;
    remote.code.caller_env = recorded_other;
    let remote = seal_receipt_built(remote, "build-one");
    let (remote, _) = publish_fixture(&mut store, &remote, &names, RunScope::Whole, b"", &results).unwrap();
    let rules = CheckRules { platforms: vec![here.into(), other.into()], ..Default::default() };
    let narrowing = Narrowing {
        here: Some(Here { platform: here.into(), tools: BTreeMap::new() }),
        build: Some("build-one".into()),
        caller_env: Some(asked),
        ..Default::default()
    };
    let standing = standing_for_key(&store.receipts("unit"), &key, &rules, &narrowing);
    assert_eq!(standing.answer.map(|answer| answer.receipt.time.started_ms), Some(1_000));
    assert!(standing.missing_platforms.is_empty());
    assert_eq!(standing.others.iter().map(|answer| &answer.receipt.id).collect::<Vec<_>>(), vec![&remote.receipt.id]);
}
