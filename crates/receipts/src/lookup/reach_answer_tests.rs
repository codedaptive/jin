use crate::receipt::Verdict::{Broken, Failed, Proven};
use crate::receipt::{RunScope, StoredReceipt, Verdict};

use super::{fixture_base, fixture_key, fixture_reach, fixture_receipt, fixture_stored, reach_answer, CheckRules};

const LINUX: &str = "linux-x86_64";

#[test]
fn reach_answer_rows() {
    let base_receipt = fixture_base(fixture_receipt("base", LINUX, 5, Proven));
    let reach =
        |id: &str, started_ms, verdict: Verdict| fixture_reach(id, LINUX, started_ms, verdict, base_receipt.clone());
    let changed = |change: fn(&mut StoredReceipt)| {
        let mut stored = reach("r1", 10, Proven);
        change(&mut stored);
        stored
    };
    let with_only = |id: &str, started_ms| {
        let mut stored = reach(id, started_ms, Proven);
        stored.receipt.only = Some(vec!["t::a".into()]);
        stored
    };
    // Each row: case, candidates, base asked for, expected answering id.
    let rows = [
        ("same base and key", vec![reach("r1", 10, Proven)], "ba5e", Some("r1")),
        ("other base", vec![reach("r1", 10, Proven)], "0the", None),
        ("other code", vec![changed(|stored| stored.receipt.code.before = "c0dd".into())], "ba5e", None),
        ("other definition", vec![changed(|stored| stored.receipt.check.definition_hash = "cd34".into())], "ba5e",
            None),
        ("scope Failed with the member", vec![changed(|stored| stored.scope = RunScope::Failed)], "ba5e", None),
        ("whole receipt only", vec![fixture_stored("w1", LINUX, 10, Proven)], "ba5e", None),
        ("newer broken reach run over an older proven one", vec![reach("r1", 10, Proven), reach("r2", 20, Broken)],
            "ba5e", None),
        ("failed reach", vec![reach("r1", 10, Failed)], "ba5e", Some("r1")),
        ("reach receipt with only names", vec![with_only("r1", 10)], "ba5e", None),
        ("only receipt newer than a sound reach receipt", vec![reach("r1", 10, Proven), with_only("r2", 20)], "ba5e",
            Some("r1")),
    ];
    let wrong: Vec<&str> = rows
        .iter()
        .filter(|(_, candidates, base, expected)| {
            let got = reach_answer(candidates, &fixture_key(), &CheckRules::default(), base);
            got.map(|answer| answer.receipt.id).as_deref() != *expected
        })
        .map(|(case, ..)| *case)
        .collect();
    assert!(wrong.is_empty(), "rows with the wrong answer: {wrong:?}");
}
