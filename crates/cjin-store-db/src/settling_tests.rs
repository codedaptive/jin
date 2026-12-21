// codechi:test zit
use crate::inputs::among_ints;
use crate::predicates::{eq, values};
use ccsrv_db::{text_of, Db, OpenMode};
use cjin_store::{History, Live, Prune, Receipt, Receipts, Unusable};
use std::sync::atomic::Ordering;

#[test]
fn prune_and_receipt_wait_until_legacy_errors_are_settled() {
    let lengths = [("70025 characters", 35000, 4489), ("72025 characters", 36000, 6489)];
    let entries = ["prune", "save_receipt", "prune_after_stop", "prune_after_stop on a budget latch"];
    for ((case, length, removed), entry) in lengths.into_iter().flat_map(|row| entries.into_iter().map(move |entry| (row, entry))) {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::open_store(dir.path(), "x", OpenMode::Write).unwrap();
        let text = format!("{}\n=== 1 skipped in 1s ===\n{}", "h".repeat(length), "t".repeat(length));
        let expected = format!("{}\n[jin: {removed} characters cut]\n{}", "h".repeat(32768), "t".repeat(32768));
        db.0.write(|store| {
            store.insert("registrations", values(&[("test", "legacy"), ("key", "key"), ("platform", "p")], &[("duration_ms", 42), ("time", 123)])).map_err(Db::kit)?;
            store.insert("observations", values(&[("id", "legacy"), ("test", "legacy"), ("key", "key"), ("outcome", "error"), ("caller", "test")], &[("forgotten", 0), ("time", 123), ("versions", 0)])).map_err(Db::kit)?;
            store.insert("outputs", values(&[("id", "legacy"), ("text", &text)], &[])).map_err(Db::kit)?;
            store.delete("call_ids", &among_ints("call_ids", "slot", &[2])).map_err(Db::kit)?;
            Ok(())
        }).unwrap();
        let state = |db: &crate::Database| db.0.read(|store| {
            let observations = store.query("observations", Some(&eq("observations", "id", "legacy")), &[], Some(1), None).map_err(Db::kit)?;
            let outputs = store.query("outputs", Some(&eq("outputs", "id", "legacy")), &[], Some(1), None).map_err(Db::kit)?;
            Ok((text_of(&observations[0], "outcome"), text_of(&outputs[0], "text")))
        }).unwrap();
        let request = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
        let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(), vec![], vec![]).unwrap();
        let reason = "the store is settling older results; the next writing call continues it, or ccjin prune settles it now";
        db.4.store(false, Ordering::Release);
        let error = match entry {
            "prune" => db.prune(&request),
            "save_receipt" => db.save_receipt(&receipt).map(|_| ()),
            "prune_after_stop" => db.prune_after_stop(&request),
            "prune_after_stop on a budget latch" => {
                db.3.mark_budget(Unusable::new("read budget"));
                assert!(db.3.budget_only(), "{case}: {entry}");
                db.prune_after_stop(&request)
            }
            _ => unreachable!(),
        }.unwrap_err();
        assert_eq!(Unusable::of(&error).unwrap().reason, reason, "{case}: {entry}");
        assert_eq!(state(&db), ("error".into(), text.clone()), "{case}: {entry}");
        if entry == "save_receipt" {
            assert_eq!(db.0.read(|store| store.count("receipts", None).map_err(Db::kit)).unwrap(), 0, "{case}: {entry}");
        }
        assert!(super::super::settle_pass::settle_pass(&db.0, None).unwrap(), "{case}");
        drop(db);
        let db = crate::open_store(dir.path(), "x", OpenMode::Write).unwrap();
        assert_eq!(state(&db), ("skipped".into(), text.clone()), "{case}");
        db.prune(&request).unwrap();
        let (outcome, output) = state(&db);
        assert_eq!(outcome, "skipped", "{case}");
        assert_eq!(output, expected, "{case}");
        assert_eq!(cjin_store::output_cut(&output), Some(removed), "{case}");
    }
}
