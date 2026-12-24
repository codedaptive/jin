// codechi:test zut
use super::prune_said::prune_said;
use cjin_store::Pruned;

#[test]
fn prune_said_reports_removals_sizes_and_compaction() {
    for (json, vacuumed, error, expected) in [
        (false, true, None, "prune removed 5 results, 2 receipts and 6 outputs.\n\
            the store was 900 bytes and is now 700 bytes.\n\
            it compacted the store's file.\n"),
        (false, false, Some("database is locked"), "prune removed 5 results, 2 receipts and 6 outputs.\n\
            the store was 900 bytes and is now 900 bytes.\n\
            it did not compact the store's file (database is locked): the space removed stays inside the file for reuse, so the store does not grow while it lasts.\n"),
        (true, true, None, r#"{"version":1,"results":5,"receipts":2,"outputs":6,"bytes_before":900,"bytes_after":700,"vacuumed":true,"vacuum_error":null,"set_aside":null}
"#),
        (true, false, Some("locked \"db\""), r#"{"version":1,"results":5,"receipts":2,"outputs":6,"bytes_before":900,"bytes_after":900,"vacuumed":false,"vacuum_error":"locked \"db\"","set_aside":null}
"#),
    ] {
        let pruned = Pruned {
            results: 5, receipts: 2, outputs: 6, bytes_before: 900,
            bytes_after: if vacuumed { 700 } else { 900 }, vacuumed, vacuum_error: error.map(String::from),
        };
        assert_eq!(prune_said(&pruned, json, None), expected, "json={json}, {pruned:?}");
    }
}

#[test]
fn prune_said_json_names_the_store_set_aside() {
    let pruned = Pruned {
        results: 5, receipts: 2, outputs: 6, bytes_before: 900, bytes_after: 700, vacuumed: true, vacuum_error: None,
    };
    let text = prune_said(&pruned, true, Some(("/r/.cjin/store.db".into(), "/r/.cjin/store-2.db".into())));
    assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), serde_json::json!({
        "version": 1, "results": 5, "receipts": 2, "outputs": 6, "bytes_before": 900, "bytes_after": 700,
        "vacuumed": true, "vacuum_error": null,
        "set_aside": {"old": "/r/.cjin/store.db", "new": "/r/.cjin/store-2.db"},
    }));
}
