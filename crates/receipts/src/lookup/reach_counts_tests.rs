use serde_json::{json, Value};

use crate::receipt::Verdict::{Failed, Flaky, Proven};
use crate::receipt::{seal_full_receipt, DurationWord, Durations, FullReceipt, Reach, RunScope};

use super::{fixture_base, fixture_key, fixture_reach, fixture_receipt, fixture_stored, reach_counts, CheckRules};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn reach_counts_rows() {
    let sound_base = fixture_base(fixture_receipt("base", LINUX, 5, Proven));
    let mut words = fixture_receipt("base", LINUX, 5, Proven);
    words.durations = Some(Durations { wall: DurationWord::Pending, cpu: DurationWord::Measured, build: DurationWord::NotObserved });
    let words_base = fixture_base(words);
    let reach = |id: &str, verdict, base_receipt| fixture_reach(id, LINUX, 10, verdict, base_receipt);
    let mut other_key = reach("r1", Proven, sound_base.clone());
    other_key.receipt.code.before = "c0dd".into();
    let mut other_definition = fixture_receipt("base", LINUX, 5, Proven);
    other_definition.check.definition_hash = "cd34".into();
    let mut nested_reach = fixture_receipt("base", LINUX, 5, Proven);
    nested_reach.selection = "reach".into();
    nested_reach.reach = Some(Reach {
        base: "0ld".into(),
        tests: Vec::new(),
        base_receipt: sound_base.clone(),
        completeness: Vec::new(),
    });
    let mut reach_selection = fixture_receipt("base", LINUX, 5, Proven);
    reach_selection.selection = "reach".into();
    let mut failed_scope = reach("r1", Proven, sound_base.clone());
    failed_scope.scope = RunScope::Failed;
    let mut only_base = fixture_receipt("base", LINUX, 5, Proven);
    only_base.selection = "only".into();
    only_base.only = Some(vec!["t::a".into()]);
    let mut with_only = reach("r1", Proven, sound_base.clone());
    with_only.receipt.only = Some(vec!["t::a".into()]);
    // Sealed with a part `Receipt` does not hold, so its id matches only the carried JSON as it is.
    let full_base: Value = serde_json::from_str(
        &seal_full_receipt(FullReceipt {
            receipt: fixture_receipt("base", LINUX, 5, Proven),
            numbers: vec![],
            reproduces: None,
            replaces: vec![],
            settles: vec![],
            skipped_tests: vec!["t::skipped".into()],
            not_counted: false,
        })
        .unwrap()
        .text,
    )
    .unwrap();
    // Changed after sealing: its "id" no longer matches its own text.
    let mut tampered = sound_base.clone();
    tampered["machine"] = json!("m2");
    let flaky_base = fixture_base(fixture_receipt("base", LINUX, 5, Flaky));
    let any = CheckRules::default();
    let mac_only = CheckRules { platforms: vec![MAC.into()], ..CheckRules::default() };
    let linux_only = CheckRules { platforms: vec![LINUX.into()], ..CheckRules::default() };
    // Each row: case, receipt, rules, flaky_ok, expected.
    let rows = [
        ("sound", reach("r1", Proven, sound_base.clone()), &any, false, true),
        ("base with duration words", reach("r1", Proven, words_base), &any, false, true),
        ("sound, its platform named", reach("r1", Proven, sound_base.clone()), &linux_only, false, true),
        ("sound, its base a full receipt with skipped names", reach("r1", Proven, full_base), &any, false, true),
        ("scope Failed with a sound member", failed_scope, &any, false, false),
        ("own verdict failed", reach("r1", Failed, sound_base.clone()), &any, false, false),
        ("scope Whole and no member", fixture_stored("w1", LINUX, 10, Proven), &any, false, false),
        ("other key", other_key, &any, false, false),
        ("other platform with platforms named", reach("r1", Proven, sound_base.clone()), &mac_only, false, false),
        ("base failed", reach("r1", Proven, fixture_base(fixture_receipt("base", LINUX, 5, Failed))), &any, false,
            false),
        ("base other definition hash", reach("r1", Proven, fixture_base(other_definition)), &any, false, false),
        ("base carries a reach member", reach("r1", Proven, fixture_base(nested_reach)), &any, false, false),
        ("base selection reach and no member", reach("r1", Proven, fixture_base(reach_selection)), &any, false, false),
        ("base id tampered", reach("r1", Proven, tampered), &any, false, false),
        ("base an only run", reach("r1", Proven, fixture_base(only_base)), &any, false, false),
        ("own only names beside a sound member", with_only, &any, false, false),
        ("own verdict flaky", reach("r1", Flaky, sound_base.clone()), &any, false, true),
        ("base flaky without flaky_ok", reach("r1", Proven, flaky_base.clone()), &any, false, false),
        ("base flaky with flaky_ok", reach("r1", Proven, flaky_base.clone()), &any, true, true),
    ];
    let wrong: Vec<&str> = rows
        .iter()
        .filter(|(_, stored, rules, flaky_ok, expected)| {
            reach_counts(stored, &fixture_key(), rules, *flaky_ok) != *expected
        })
        .map(|(case, ..)| *case)
        .collect();
    assert!(wrong.is_empty(), "rows with the wrong answer: {wrong:?}");
}
