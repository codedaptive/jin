// codechi:test zut
use super::shown;
use cjin_store::{History, Observations, SavedRun};
use store_memory::Memory;

#[test]
fn shown_selects_findings_or_one_result() {
    let db = Memory::default();
    let id = db.save_run(&SavedRun {
        test: "p:t", key: "k", rows: &[], duration_ms: 1, platform: "p", outcome: "fail",
        output: "boom\n", caller: "test", group: None,
    }).unwrap();
    db.save_finding("kind", "p:t", &[], "message").unwrap();
    db.save_finding("listing", "root", &[], "crates/a\tx\tmissing tool").unwrap();
    db.save_finding("listing", "empty", &[], "crates/b\tx\t").unwrap();
    for (result, expected) in [
        (Some(id.as_str()), "boom\n"),
        (None, "kind: message\nlisting: the tests of crates/a could not be listed: missing tool\n"),
    ] {
        assert_eq!(shown(&db, result), Ok(expected.into()), "{result:?}");
    }
}
