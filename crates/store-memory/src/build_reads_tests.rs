// codechi:test zut
use super::{BuildReads, Memory, Row};
use cjin_rows::WT;

#[test]
fn save_build_reads() {
    let key = ("unit".into(), "artifact".into());
    for (hash, unchanged) in [("first", true), ("second", false)] {
        let store = Memory::default();
        store.0.lock().unwrap().builds.insert(key.clone(), (
            vec![Row::new(WT, "file", "first")], "2000-01-01T00:00:00Z".into(),
        ));
        let before = store.0.lock().unwrap().clone();
        store.save_build_reads("unit", "artifact", &[Row::new(WT, "file", hash)]).unwrap();
        let state = store.0.lock().unwrap();
        let (rows, stamp) = &state.builds[&key];
        assert_eq!(*state == before, unchanged, "{hash}");
        assert_eq!(stamp == "2000-01-01T00:00:00Z", unchanged, "{hash}");
        assert_eq!(rows, &[Row::new(WT, "file", hash)], "{hash}");
    }
}
