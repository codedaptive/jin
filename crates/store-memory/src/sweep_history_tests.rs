// codechi:test zut
use super::Memory;
use cjin_store::{History, Invocation, Live, Prune};

#[test]
fn prune_all_moves_the_event_cutoff_with_the_twentieth_newest_invocation() {
    let store = Memory::default();
    let prune = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    let call = Invocation {
        caller: "caller", kind: "prove", reason: "", picked: 0, answered: 0, ran: 0, refused: 0, seconds: 0,
    };
    store.save_invocation(&call).unwrap();
    store.save_finding("error", "a", &[], "between calls").unwrap();
    for _ in 1..20 {
        store.save_invocation(&call).unwrap();
    }
    store.prune_all(&prune).unwrap();
    assert_eq!(store.findings().unwrap(), vec![("error".into(), "between calls".into())]);
    store.save_invocation(&call).unwrap();
    store.prune_all(&prune).unwrap();
    assert!(store.findings().unwrap().is_empty());
}
