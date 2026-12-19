use super::MissingStore;
use cjin_store::{History, Holder, Live, Observations, Prune, SavedRun, Unusable};
use store_memory::Memory;

#[test]
fn read_write_and_report_by_store_state() {
    let tagged = || format!("lookup: {}", Unusable::new("deadline"));
    for (read, write, value, saved, reason, stopped) in [
        (Ok(3), Ok(7), 3, Ok(7), None, false),
        (Err("row 9".into()), Ok(7), 0, Ok(7), Some("row 9"), false),
        (Err(tagged()), Ok(7), 0, Ok(2), Some("store unusable for this call: deadline"), true),
        (Ok(3), Err("4:disk full".into()), 3, Ok(2), Some("store unusable for this call: disk full"), true),
        (Ok(3), Err("refused".into()), 3, Ok(2), Some("refused"), true),
        (Ok(3), Err("refused: conflict".into()), 3, Err("refused: conflict".into()), None, false),
        (Err("row 9".into()), Err(tagged()), 0, Ok(2), Some("deadline"), true),
    ] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        assert_eq!(store.read(|_| read), value, "{reason:?}");
        assert_eq!(store.write(2, |_| write), saved, "{reason:?}");
        assert_eq!(store.unusable(), stopped, "{reason:?}");
        match reason {
            Some(token) => assert!(store.said().unwrap().contains(token), "{token}"),
            None => assert_eq!(store.said(), None),
        }
        if stopped {
            let mut calls = 0;
            assert_eq!(store.read(|_| { calls += 1; Ok(5) }), 0);
            assert_eq!(store.write(4, |_| { calls += 1; Ok(6) }), Ok(4));
            assert_eq!(calls, 0);
        }
    }
}

fn retention_forwarders(unusable: bool) {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    let id = store.start_call(42, 123).unwrap();
    assert_eq!(store.unclosed_calls().unwrap(), vec![cjin_store::OpenCall { id, pid: 42, started_ms: 123 }]);
    fn run(key: &str) -> SavedRun<'_> {
        SavedRun { test: "test", key, rows: &[], duration_ms: 1, platform: "test", outcome: "pass", output: "output", caller: "test", group: None }
    }
    let oldest = memory.save_runs(&[run("0")]).unwrap().remove(0);
    for key in ["1", "2", "3", "4", "5"] {
        memory.save_runs(&[run(key)]).unwrap();
    }
    if unusable {
        store.write((), |_| Err("disk full".into())).unwrap();
    }
    let holder = Holder { folder: "folder".into(), commit: Some("commit".into()), results: vec![], receipts: vec![] };
    store.close_call(id, Some(&holder)).unwrap();
    let new_id = store.start_call(43, 124).unwrap();
    let open = memory.unclosed_calls().unwrap();
    assert!(open.iter().any(|call| call.id == new_id && call.pid == 43));
    assert_eq!(open.iter().any(|call| call.id == id), unusable);
    let ids = store.save_runs_made_with(&[run("6"), run("7")], "runner", &[("tool".into(), "1".into())]).unwrap();
    assert_eq!(ids.len(), 2);
    if unusable {
        assert_eq!(ids, vec!["", ""]);
    } else {
        assert!(ids.iter().all(|id| !id.is_empty()));
        assert_eq!(memory.output_for(&ids[0]).unwrap(), Some("output".into()));
    }
    store.prune(&Prune {
        versions: vec![("runner".into(), vec![("tool".into(), "2".into())])],
        live: Some(Live { folders: vec![], commits: vec![] }),
    }).unwrap();
    assert_eq!(memory.output_for(&oldest).unwrap().is_some(), unusable);
    if !unusable {
        assert_eq!(memory.output_for(&ids[0]).unwrap(), None);
        assert_eq!(memory.output_for(&ids[1]).unwrap(), None);
    }
}

macro_rules! retention_forwarder_rows {
    ($($name:ident: $unusable:literal),+ $(,)?) => {
        $(#[test] fn $name() { retention_forwarders($unusable); })+
    };
}

retention_forwarder_rows! {
    retention_forwarders_usable: false,
    retention_forwarders_unusable: true,
}
