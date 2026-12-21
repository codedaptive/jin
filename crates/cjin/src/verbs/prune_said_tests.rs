// codechi:test zut
use super::prune_said::prune_said;
use cjin_store::Pruned;

#[test]
fn prune_said_reports_counts_compaction_or_why_nothing_was_judged() {
    let done = Pruned { results: 7, receipts: 3, outputs: 5, bytes_before: 900, bytes_after: 400, vacuumed: true };
    let pending = Pruned { vacuumed: false, bytes_after: 900, ..done };
    for (pruned, json, expected) in [
        (Some(&done), false, "prune removed 7 results, 3 receipts and 5 outputs.\n\
            the store was 900 bytes and is now 400 bytes.\n\
            it compacted the store's file and held the store meanwhile: other calls found it not ready and stopped (rule 7.8).\n"),
        (Some(&pending), false, "prune removed 7 results, 3 receipts and 5 outputs.\n\
            the store was 900 bytes and is now 900 bytes.\n\
            it could not compact the store's file; the next cjin prune tries again.\n"),
        (Some(&done), true, r#"{"version":1,"pruned":true,"results":7,"receipts":3,"outputs":5,"bytes_before":900,"bytes_after":400,"vacuumed":true}
"#),
        (None, false, "prune removed nothing: git did not answer for the live branches and folders, so no result could be judged (rule 12.5). The same command tries again.\n"),
        (None, true, r#"{"version":1,"pruned":false,"reason":"git did not answer for the live branches and folders"}
"#),
    ] {
        assert_eq!(prune_said(pruned, json), expected, "{pruned:?}, json={json}");
    }
}
