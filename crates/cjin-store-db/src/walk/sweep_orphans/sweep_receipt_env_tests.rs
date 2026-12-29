// codechi:test zut
use super::super::tests::DamagedSets;
use super::sweep_receipt_env;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::TypedValue::Text;
use cjin_store::UnreadKind;

#[test]
fn sweep_receipt_env_asks_owners_once_in_batches_and_removes_only_absent_ones() {
    let store = DamagedSets { env_owners: CHUNK + 1, ..DamagedSets::default() };
    let mut unread = Vec::new();
    sweep_receipt_env(&store, &mut unread).unwrap();
    assert_eq!(*store.asked.lock().unwrap(), [CHUNK, 1]);
    let mut swept = store.swept.lock().unwrap().clone();
    swept.sort_by_key(|key| format!("{key:?}"));
    assert_eq!(swept, [
        (Text("r0000".into()), Text("A".into())), (Text("r0000".into()), Text("B".into())),
        (Text("r0400".into()), Text("A".into())), (Text("r0400".into()), Text("B".into())),
    ]);
    let mut keys: Vec<_> = unread.iter().map(|item| {
        assert_eq!(item.unread.kind, UnreadKind::StoredRecord { meaning: "the prune removed it." });
        assert!(item.unread.reason.contains("receipt"), "{:?}", item.unread);
        (item.key.clone(), item.unread.name.clone())
    }).collect();
    keys.sort_by_key(|key| format!("{key:?}"));
    let mut expected: Vec<_> = ["r0000", "r0400"].into_iter().flat_map(|owner| {
        ["A", "B"].map(move |name| (["stored", "receipt_caller_env", owner, name]
            .map(|value| Some(Text(value.into()))).to_vec(), name.to_owned()))
    }).collect();
    expected.sort_by_key(|key| format!("{key:?}"));
    assert_eq!(keys, expected);
}
