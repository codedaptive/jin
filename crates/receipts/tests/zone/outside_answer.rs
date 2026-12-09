use receipts::{
    answer_on_platform, current_platform, key_of, narrowed_candidates, open_store, seal_receipt_built,
    CheckRules, Narrowing, OutsideEntry, OutsideState, RunScope, Verdict,
};
use serde_json::json;
use tempfile::tempdir;

use crate::store::publish_fixture;
use crate::support::receipt;

#[test]
fn outside_state_narrows_run_answers() {
    let rows = [
        ("matching state answers", "a1", None, Some(1_000)),
        ("newer receipt under another state shadows", "a1", Some("build-one"), None),
        ("newest matching state answers", "b2", Some("build-one"), Some(2_000)),
        ("different state does not answer", "b2", None, None),
    ];
    for (case, asked_digest, newer_build, expected_started_ms) in rows {
        let repo = tempdir().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let platform = current_platform();
        let outside = |digest: &str| vec![OutsideEntry {
            entry: "../lab".into(),
            state: OutsideState::File { digest: digest.into() },
        }];
        let (plain, _, names) = receipt(RunScope::Whole, &platform, 1_000, Verdict::Proven);
        let mut older = plain.receipt;
        older.code.outside = outside("a1");
        let key = key_of(&older);
        let older = seal_receipt_built(older, "build-one");
        let results = json!([{"name": "suite::one"}, {"name": "suite::two"}]);
        publish_fixture(&mut store, &older, &names, RunScope::Whole, b"", &results).unwrap();
        if let Some(build) = newer_build {
            let (plain, _, names) = receipt(RunScope::Whole, &platform, 2_000, Verdict::Proven);
            let mut newer = plain.receipt;
            newer.code.outside = outside("b2");
            let newer = seal_receipt_built(newer, build);
            publish_fixture(&mut store, &newer, &names, RunScope::Whole, b"", &results).unwrap();
        }
        let narrowing = Narrowing { build: Some("build-one".into()), outside: Some(outside(asked_digest)), ..Default::default() };
        let candidates = narrowed_candidates(&store.receipts("unit"), &narrowing);
        let answer = answer_on_platform(&candidates, &key, &CheckRules::default(), &platform);
        assert_eq!(answer.answer.map(|answer| answer.receipt.time.started_ms), expected_started_ms, "{case}");
    }
}
