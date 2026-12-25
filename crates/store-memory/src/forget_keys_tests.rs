// codechi:test zut
use super::{forget_keys, Forgetting, State};
use cjin_store::{Observation, RecordTime, SavedRun};

#[test]
fn counts_only_newly_forgotten_records() {
    let runs = [SavedRun { test: "t", key: "k", rows: &[], duration_ms: 1, platform: "local",
        outcome: "pass", output: "", caller: "", group: None }];
    let kept = ["keep".into()];
    for (key, policy, count, flags) in [
        ("k", Forgetting::all(), 0, [true, false, false, false]),
        ("missing", Forgetting::passes(), 0, [true, false, false, false]),
        ("k", Forgetting::passes(), 2, [true, true, false, true]),
        ("k", Forgetting::replacing(&runs, "t", "k", &kept), 2, [true, false, true, true]),
    ] {
        let mut state = State::default();
        state.index.insert(("t".into(), "k".into()), (1, 1));
        state.lost.insert(("t".into(), "k".into()));
        let records = state.runs.entry(("t".into(), "k".into())).or_default();
        for (id, outcome, forgotten) in [
            ("gone", "pass", true), ("keep", "pass", false), ("failed", "fail", false), ("new", "pass", false),
        ] {
            records.push((Observation { time: RecordTime::At(1), id: id.into(), outcome: outcome.into(), cjin: None }, forgotten, String::new(), None, 1));
        }
        assert_eq!(forget_keys(&mut state, "t", &[key.into()], &policy), count, "{key} {policy:?}");
        let records = &state.runs[&("t".into(), "k".into())];
        assert_eq!(records.iter().map(|r| r.1).collect::<Vec<_>>(), flags, "{key} {policy:?}");
    }
}
