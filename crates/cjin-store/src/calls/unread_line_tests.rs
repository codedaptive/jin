// codechi:test zut
use super::{Unread, UnreadKind};

#[test]
fn unread_line() {
    for (kind, reason, expected) in [
        (UnreadKind::CallRecord, "its folder cannot be read", "a call record Jin cannot read (its folder cannot be read); it holds nothing"),
        (UnreadKind::Hold, "its time cannot be read", "a hold Jin cannot read (its time cannot be read); it holds nothing"),
    ] {
        let unread = Unread { kind, name: "ignored".into(), reason: reason.into() };
        assert_eq!(unread.to_string(), expected);
    }
}
