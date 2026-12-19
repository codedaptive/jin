// codechi:test zit
use crate::open_store;
use ccsrv_db::{Db, OpenMode};
use cjin_store::{Deadline, History, Live, Observations, Prune, Receipt, Receipts, SavedRun};
use std::time::Duration;

#[test]
fn prune_past_its_budget_stops_keeps_the_cursor_and_returns_ok() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    for i in 0..60 {
        let receipt = Receipt::new(
            format!("n{i:02}"), "zut".into(), "c1".into(), Default::default(),
            Default::default(), vec![], Default::default(),
        ).unwrap();
        db.save_receipt(&receipt).unwrap();
    }
    let ids: Vec<_> = (1..=7).map(|i| {
        db.save_run(&SavedRun {
            test: "a", key: &format!("k{i}"), rows: &[], duration_ms: 42, platform: "p",
            outcome: "pass", output: "log", caller: "test", group: None,
        }).unwrap()
    }).collect();
    let request = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    let budgeted = open_store(dir.path(), "proof", OpenMode::Write).unwrap()
        .with_deadline(Deadline::new(Duration::ZERO));
    assert_eq!(budgeted.prune(&request), Ok(()));

    let fresh = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let cursor = || fresh.0.read(|store| {
        store.query("prune_cursor", None, &[], Some(1), None).map_err(Db::kit)
    }).unwrap();
    assert_eq!(cursor().len(), 1);
    assert_eq!(fresh.output_for(&ids[0]).unwrap().as_deref(), Some("log"));
    assert_eq!(fresh.prune(&request), Ok(()));
    for id in &ids[..2] {
        assert_eq!(fresh.output_for(id).unwrap(), None);
    }
    for id in &ids[2..] {
        assert_eq!(fresh.output_for(id).unwrap().as_deref(), Some("log"));
    }
    assert!(cursor().is_empty());
}
