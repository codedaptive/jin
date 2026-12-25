// codechi:test zut
use super::{remove_standing_on, State};
use cjin_store::{Held, HeldTest, Receipt};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn removes_holders_and_their_ancestors_in_place() {
    let proof = |id: &str, test: &str, child: Option<&str>| {
        let receipt = Receipt::new(id.into(), "zut".into(), "h".into(), Default::default(), Default::default(),
            vec![HeldTest { test: test.into(), result: id.into(), outcome: "pass".into() }],
            child.into_iter().map(|c| (c.into(), "pass".into())).collect()).unwrap();
        (id.to_string(), receipt)
    };
    for (tests, own, removed, remaining, deferred) in [
        (vec!["target"], Some(1), vec!["leaf", "parent", "root"], vec!["z", "a"], vec![]),
        (vec![], None, vec![], vec!["root", "z", "parent", "leaf", "a"], vec![]),
        (vec!["target"], None, vec!["root"], vec!["z", "parent", "leaf", "a"], vec!["leaf", "parent"]),
    ] {
        let mut state = State::default();
        state.receipts = vec![proof("root", "r", Some("parent")), proof("z", "other", None),
            proof("parent", "p", Some("leaf")), proof("leaf", "target", None), proof("a", "another", None)];
        for (id, _) in &state.receipts {
            state.receipt_envs.insert(id.clone(), Default::default());
            state.receipt_configs.insert(id.clone(), "config".into());
        }
        state.call_holds.insert(1, ("1970-01-01T00:00:01Z".into(), Held {
            receipts: vec!["leaf".into(), "parent".into(), "a".into()], ..Held::default()
        }));
        state.call_holds.insert(2, ("1970-01-01T00:00:00Z".into(), Held {
            receipts: vec!["root".into()], ..Held::default()
        }));
        remove_standing_on(&mut state, &tests, own, UNIX_EPOCH + Duration::from_secs(3601));
        for id in removed {
            assert!(!state.receipt_envs.contains_key(id) && !state.receipt_configs.contains_key(id), "{id}");
        }
        for &id in &remaining {
            assert!(state.receipt_envs.contains_key(id) && state.receipt_configs.contains_key(id), "{id}");
        }
        assert_eq!(state.doomed.into_iter().collect::<Vec<_>>(), deferred, "{tests:?} {own:?}");
        assert_eq!(state.receipts.into_iter().map(|r| r.0).collect::<Vec<_>>(), remaining, "{tests:?} {own:?}");
    }
}
