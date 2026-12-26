// codechi:test zut
use super::shown;
use cjin_store::{History, Observations, SavedRun};
use store_memory::Memory;

#[test]
fn shown_selects_findings_or_one_result() {
    let db = Memory::default();
    let run = |test, output| SavedRun {
        test, key: "k", rows: &[], duration_ms: 1, platform: "p", outcome: "fail", reason: None,
        output, caller: "test", group: None,
    };
    let id = db.save_run(&run("p:t", "boom\n")).unwrap();
    let cleared = db.save_run(&SavedRun { outcome: "error", ..run("p:cleared", "cleared\n") }).unwrap();
    db.forget_test("p:cleared", &["k".into()], None).unwrap();
    let replaced = db.save_run(&run("p:replaced", "old\n")).unwrap();
    let replacement = db.save_runs_replacing(
        &[run("p:replaced", "new\n")], "", "", &[], &[("p:replaced".into(), vec!["k".into()])], &[],
    ).unwrap().remove(0);
    db.save_finding("kind", "p:t", &[], "message").unwrap();
    db.save_finding("listing", "root", &[], "crates/a\tx\tmissing tool").unwrap();
    db.save_finding("listing", "empty", &[], "crates/b\tx\t").unwrap();
    let unknown = |id: &str| Err(format!("4:show knows no result {id}.\ntool fault: usage; slower path: cjin show --help"));
    for (result, expected) in [
        (Some(id.as_str()), Ok("boom\n".into())),
        (Some(cleared.as_str()), unknown(&cleared)),
        (Some(replaced.as_str()), unknown(&replaced)),
        (Some(replacement.as_str()), Ok("new\n".into())),
        (None, Ok("kind: message\nlisting: the tests of crates/a could not be listed: missing tool\n".into())),
    ] {
        assert_eq!(shown(&db, result), expected, "{result:?}");
    }
}
