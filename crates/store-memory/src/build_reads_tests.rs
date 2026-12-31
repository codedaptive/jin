// codechi:test zut
use super::{BuildReads, CallKind, CallStart, History, Live, Memory, Prune, Row};
use cjin_rows::WT;

fn age(store: &Memory) {
    let key = (String::from("unit"), String::from("artifact"));
    store.0.lock().unwrap().builds.get_mut(&key).unwrap().1 = "2000-01-01T00:00:00Z".into();
}

#[test]
fn save_build_reads() {
    let key = (String::from("unit"), String::from("artifact"));
    for (name, hash, aged, on_call, open) in [
        ("the same rows", "first", true, false, 0),
        ("other rows", "second", true, false, 0),
        ("the same rows on a call", "first", true, true, 1),
        ("the same rows back to back", "first", false, false, 0),
        ("the same rows back to back on a call", "first", false, true, 1),
    ] {
        let store = Memory::default();
        store.save_build_reads("unit", "artifact", &[Row::new(WT, "file", "first")]).unwrap();
        if aged {
            age(&store);
        }
        let stored = store.0.lock().unwrap().builds[&key].1.clone();
        if on_call {
            store.start_call(&CallStart {
                pid: 7, started_ms: 70, folder: "/work".into(), commit: None, kind: CallKind::Prove,
            }).unwrap();
        }
        assert_eq!(store.unclosed_calls().unwrap().len(), 0, "{name}");
        store.save_build_reads("unit", "artifact", &[Row::new(WT, "file", hash)]).unwrap();
        assert_eq!(store.unclosed_calls().unwrap().len(), open, "{name}");
        let state = store.0.lock().unwrap();
        let (rows, stamp) = &state.builds[&key];
        assert!(*stamp > stored, "{name}: {stamp} after {stored}");
        assert_eq!(rows, &[Row::new(WT, "file", hash)], "{name}");
    }
}

#[test]
fn build_reads() {
    let key = (String::from("unit"), String::from("artifact"));
    let store = Memory::default();
    let rows = [Row::new(WT, "file", "first")];
    store.save_build_reads("unit", "artifact", &rows).unwrap();
    store.0.lock().unwrap().builds.get_mut(&key).unwrap().1 = "2999-01-01T00:00:00Z".into();
    assert_eq!(store.build_reads("unit", "artifact").unwrap(), Some(rows.to_vec()));
    assert_eq!(store.0.lock().unwrap().builds[&key].1, "2999-01-01T00:00:01Z");
}

#[test]
fn a_repeated_save_keeps_an_aged_build_through_prune_all() {
    let store = Memory::default();
    let rows = [Row::new(WT, "file", "first")];
    store.save_build_reads("unit", "artifact", &rows).unwrap();
    age(&store);
    store.save_build_reads("unit", "artifact", &rows).unwrap();
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    assert_eq!(store.build_reads("unit", "artifact").unwrap(), Some(vec![Row::new(WT, "file", "first")]));
}
