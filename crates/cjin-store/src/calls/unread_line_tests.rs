// codechi:test zut
use super::{Unread, UnreadKind};

#[test]
fn unread_line() {
    for (kind, name, reason, expected) in [
        (UnreadKind::CallRecord, "ignored", "its folder cannot be read", "a call record Jin cannot read (its folder cannot be read); it holds nothing"),
        (UnreadKind::EnvDigestRewritten { variable: "PATH".into() }, "group", "replaced", "group: PATH: replaced"),
        (UnreadKind::Hold, "ignored", "its time cannot be read", "a hold Jin cannot read (its time cannot be read); it holds nothing"),
        (UnreadKind::InputRecord, "p:tests/a.py::t", "its hash cannot be read", "p:tests/a.py::t: an input Jin cannot read (its hash cannot be read)"),
        (UnreadKind::Receipt, "zone:a zut c1", "its tests cannot be parsed", "zone:a zut c1: a receipt Jin cannot read (its tests cannot be parsed); it is missing"),
        (UnreadKind::StoredRecord { meaning: "it is left as it is." }, "the store's first commit", "its time cannot be read", "the store's first commit: a stored record cannot be read (its time cannot be read); it is left as it is."),
        (UnreadKind::StoredRecord { meaning: "it is not shown." }, "call 7", "its id cannot be read", "call 7: a stored record cannot be read (its id cannot be read); it is not shown."),
        (UnreadKind::ResultRecord { id: Some("raw-id".into()), serial: Some(41), meaning: "the prune removed it." }, "a", "unreadable time", "a: a stored record cannot be read (unreadable time); the prune removed it."),
        (UnreadKind::ResultRecord { id: None, serial: None, meaning: "it is kept, so no older result answers for the test." }, "the store's results", "unreadable id", "the store's results: a stored record cannot be read (unreadable id); it is kept, so no older result answers for the test."),
    ] {
        let unread = Unread { kind, name: name.into(), reason: reason.into() };
        assert_eq!(unread.to_string(), expected);
    }
}
