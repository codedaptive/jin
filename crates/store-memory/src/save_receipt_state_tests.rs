// codechi:test zut
use super::{save_receipt_state, Receipt, State};
use cjin_store::{HeldTest, Observation, RecordTime, REFUSED_RECEIPT};

#[test]
fn saving_a_deferred_id_after_validation_is_a_fresh_save() {
    let mut state = State::default();
    let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
        vec![], vec![("child".into(), "pass".into())]).unwrap();
    let id = receipt.id();
    state.receipts.push((id.clone(), receipt.clone()));
    state.doomed.insert(id.clone());
    state.receipt_envs.insert(id.clone(), Default::default());
    state.receipt_configs.insert(id.clone(), "old".into());
    assert!(save_receipt_state(&mut state, &receipt, &Default::default()).unwrap_err().starts_with(cjin_store::REFUSED_RECEIPT));
    assert!(state.doomed.contains(&id));
    let child = Receipt::new("leaf".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
        vec![], vec![]).unwrap();
    state.receipts.push(("child".into(), child));
    assert_eq!(save_receipt_state(&mut state, &receipt, &Default::default()).unwrap(), id);
    assert_eq!(state.receipts.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(), ["child", id.as_str()]);
    assert!(!state.doomed.contains(&id));
    assert!(!state.receipt_envs.contains_key(&id));
    assert!(!state.receipt_configs.contains_key(&id));
}

#[test]
fn reserved_result_requires_a_live_row_for_the_named_test() {
    let staged = "staged-result-0000000000000012-00000001-0000000000000001";
    for (id, source, forgotten, refused) in [
        (staged, None, false, true),
        (staged, Some("other"), false, true),
        (staged, Some("t"), true, true),
        (staged, Some("t"), false, false),
        ("ordinary-unknown", None, false, false),
    ] {
        let mut state = State::default();
        if let Some(test) = source {
            let obs = Observation { time: RecordTime::At(1), id: id.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None };
            state.add_run((test.into(), "key".into()), (obs, forgotten, String::new(), None, 1));
        }
        let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
            vec![HeldTest { test: "t".into(), result: id.into(), outcome: "pass".into() }], vec![]).unwrap();
        let result = save_receipt_state(&mut state, &receipt, &Default::default());
        if refused {
            assert!(result.unwrap_err().starts_with(REFUSED_RECEIPT), "{source:?} {forgotten}");
            assert!(state.receipts.is_empty());
        } else {
            assert_eq!(result.unwrap(), receipt.id(), "{id}");
        }
    }
}

#[test]
fn held_result_lookup_stays_within_its_test() {
    for (held_test, result, refused) in [("t1", "run", false), ("t2", "", true)] {
        let mut state = State::default();
        for (test, id, outcome, serial) in [("t0", "", "pass", 1), ("t2", "", "pass", 2),
            ("t2", "run", "pass", 3), ("t2", "failure", "fail", 4)] {
            let obs = Observation { time: RecordTime::At(serial), id: id.into(), outcome: outcome.into(), cjin: None, reason: None, duration_ms: None };
            state.add_run((test.into(), "code".into()), (obs, false, "output".into(), None, serial));
        }
        let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
            vec![HeldTest { test: held_test.into(), result: result.into(), outcome: "pass".into() }], vec![]).unwrap();
        let answer = save_receipt_state(&mut state, &receipt, &Default::default());
        if refused {
            assert!(answer.unwrap_err().starts_with(REFUSED_RECEIPT), "{held_test}");
        } else {
            assert_eq!(answer.unwrap(), receipt.id(), "{held_test}");
        }
    }
}
