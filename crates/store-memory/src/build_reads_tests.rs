// codechi:test zut
use super::{BuildReads, CallKind, CallStart, History, Memory, Row};
use cjin_rows::WT;

#[test]
fn save_build_reads() {
    let key = ("unit".into(), "artifact".into());
    for (name, hash, on_call, open) in [
        ("the same rows", "first", false, 0),
        ("other rows", "second", false, 0),
        ("the same rows on a call", "first", true, 1),
    ] {
        let store = Memory::default();
        if on_call {
            store.start_call(&CallStart {
                pid: 7, started_ms: 70, folder: "/work".into(), commit: None, kind: CallKind::Prove,
            }).unwrap();
        }
        store.0.lock().unwrap().builds.insert(key.clone(), (
            vec![Row::new(WT, "file", "first")], "2000-01-01T00:00:00Z".into(),
        ));
        let before = store.0.lock().unwrap().clone();
        store.save_build_reads("unit", "artifact", &[Row::new(WT, "file", hash)]).unwrap();
        assert_eq!(store.unclosed_calls().unwrap().len(), open, "{name}");
        let state = store.0.lock().unwrap();
        let (rows, stamp) = &state.builds[&key];
        assert!(*state != before, "{name}");
        assert_ne!(stamp, "2000-01-01T00:00:00Z", "{name}");
        assert_eq!(rows, &[Row::new(WT, "file", hash)], "{name}");
    }
}
