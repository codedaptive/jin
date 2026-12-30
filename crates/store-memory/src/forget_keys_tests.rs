// codechi:test zut
use super::{forget_keys, Forgetting, State};
use cjin_store::{Observation, RecordTime, RunnerKinds, SavedRun};

#[test]
fn only_a_readable_standing_pass_can_dispute_a_failure() {
    for (pass, forgotten, count, flags) in [
        ("", false, 0, [false, false]),
        ("gone", true, 0, [true, false]),
        ("live", false, 2, [true, true]),
    ] {
        let mut state = State::default();
        let key = ("t".into(), "k".into());
        if pass.is_empty() {
            state.unreadable.insert(String::new(), "its id cannot be read".into());
        }
        for (time, id, outcome, cleared) in [(1, pass, "pass", forgotten), (2, "failure", "fail", false)] {
            let obs = Observation { time: RecordTime::At(time), id: id.into(), outcome: outcome.into(), cjin: None, reason: None, duration_ms: None };
            state.add_run(key.clone(), (obs, cleared, String::new(), None, time));
        }
        assert_eq!(forget_keys(&RunnerKinds::new(), &mut state, "t", &["k".into()], &Forgetting::all()), count, "{pass}");
        assert_eq!(state.runs[&key].iter().map(|r| r.1).collect::<Vec<_>>(), flags, "{pass}");
    }
}

#[test]
fn counts_only_newly_forgotten_records() {
    let runs = [SavedRun { test: "t", key: "k", rows: &[], duration_ms: Some(1), platform: "local",
        outcome: "pass", reason: None, output: "", caller: "", group: None }];
    let kept = ["keep".into()];
    let replacing = Forgetting::replacing(&RunnerKinds::new(), &runs, "t", "k", &kept);
    for (key, policy, lost, count, flags) in [
        ("k", Forgetting::all(), true, 0, [true, false, false, false]),
        ("missing", Forgetting::every(), true, 0, [true, false, false, false]),
        ("k", Forgetting::every(), true, 3, [true, true, true, true]),
        ("k", replacing, true, 2, [true, false, true, true]),
        ("k", Forgetting::all(), false, 0, [true, false, false, false]),
        ("k", Forgetting::every(), false, 3, [true, true, true, true]),
        ("k", replacing, false, 2, [true, false, true, true]),
    ] {
        let mut state = State::default();
        state.index.insert(("t".into(), "k".into()), (Some(1), 1));
        if lost {
            state.lost.insert(("t".into(), "k".into()));
        } else {
            state.unreadable.insert("new".into(), "bad reason".into());
        }
        for (id, outcome, forgotten) in [
            ("gone", "pass", true), ("keep", "pass", false), ("failed", "skipped", false), ("new", "pass", false),
        ] {
            let obs = Observation { time: RecordTime::At(1), id: id.into(), outcome: outcome.into(), cjin: None, reason: None, duration_ms: None };
            state.add_run(("t".into(), "k".into()), (obs, forgotten, String::new(), None, 1));
        }
        assert_eq!(forget_keys(&RunnerKinds::new(), &mut state, "t", &[key.into()], &policy), count, "{key} {policy:?}");
        let records = &state.runs[&("t".into(), "k".into())];
        assert_eq!(records.iter().map(|r| r.1).collect::<Vec<_>>(), flags, "{key} {policy:?}");
    }
}
