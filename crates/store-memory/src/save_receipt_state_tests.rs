// codechi:test zut
use super::{save_receipt_state, Receipt, State};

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
    assert!(save_receipt_state(&mut state, &receipt).unwrap_err().starts_with(cjin_store::REFUSED_RECEIPT));
    assert!(state.doomed.contains(&id));
    let child = Receipt::new("leaf".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
        vec![], vec![]).unwrap();
    state.receipts.push(("child".into(), child));
    assert_eq!(save_receipt_state(&mut state, &receipt).unwrap(), id);
    assert_eq!(state.receipts.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(), ["child", id.as_str()]);
    assert!(!state.doomed.contains(&id));
    assert!(!state.receipt_envs.contains_key(&id));
    assert!(!state.receipt_configs.contains_key(&id));
}
