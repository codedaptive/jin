use super::{listing, pending, values, StorageRow};
use ccsrv_db::persistence_kit::TypedValue::{Blob, Int, Null};
use cjin_store::UnreadKind;

#[test]
fn listing_omits_unreadable_pending_files_but_not_plain_feedback() {
    for files in ["[", r#"[["file","path"]]"#] {
        let row = |test, message| StorageRow::new(values(&[("id", message), ("kind", "pending"),
            ("test", test), ("message", message), ("files", files)], &[("time", 4)]));
        let mut unread = Vec::new();
        let shown = listing(&[row("case", "hidden"), row("", "feedback")], &mut unread);
        assert_eq!(shown, [("pending".into(), "feedback".into())], "{files}");
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].unread.name, "case");
        assert_eq!(unread[0].unread.kind, UnreadKind::StoredRecord { meaning: "it is not shown." });
        assert!(unread[0].unread.reason.contains("files"));
    }
}

#[test]
fn unreadable_time_follows_even_the_highest_readable_time() {
    for time in [Null, Blob(vec![1])] {
        let row = |test, at| {
            let mut cells = values(&[("id", test), ("test", test), ("kind", "pending"), ("message", test), ("files", "[]")], &[]);
            cells.insert("time".into(), at);
            StorageRow::new(cells)
        };
        let mut unread = Vec::new();
        let shown = listing(&[row("unknown", time), row("latest", Int(i64::MAX))], &mut unread);
        assert_eq!(shown, [("pending".into(), "latest".into()), ("pending".into(), "unknown".into())]);
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].unread.name, "unknown");
        assert_eq!(unread[0].unread.kind, UnreadKind::StoredRecord { meaning: "it is left as it is." });
    }
}

#[test]
fn pending_accepts_empty_text_but_not_absent_message_or_files() {
    for (cells, missing) in [
        (values(&[("message", "")], &[]), "files"),
        (values(&[("files", "[]")], &[]), "message"),
    ] {
        assert!(pending(&StorageRow::new(cells)).unwrap_err().contains(missing));
    }
    let cells = values(&[("message", ""), ("files", "[]")], &[]);
    assert_eq!(pending(&StorageRow::new(cells)), Ok((String::new(), vec![])));
}
