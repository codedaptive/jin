// codechi:test zut
use crate::store_call::StoreCall;
use cjin_store::{Unread, UnreadKind};

#[test]
fn unread_findings() {
    let call = StoreCall::saying(|_| {});
    call.record_unreadable("p:t", "unknown outcome", &["first".into()]);
    call.record_unreadable("p:t", "unknown outcome", &["second".into()]);
    call.newest_missing("p:newest", "unknown outcome");

    let result = |id: Option<&str>, name: &str| Unread {
        kind: UnreadKind::ResultRecord { id: id.map(Into::into), serial: None, meaning: "it is kept." },
        name: name.into(),
        reason: "unknown outcome".into(),
    };
    let findings = vec![
        result(Some("first"), "p:t"),
        result(Some("third"), "p:t"),
        Unread { reason: "different text".into(), ..result(Some("third"), "p:t") },
        result(None, "p:t"),
        Unread { kind: UnreadKind::Hold, name: "first".into(), reason: "bad time".into() },
        result(Some("second"), "p:t"),
        result(Some("p:t"), "test-name id"),
        result(Some("p:newest"), "newest-name id"),
        result(None, "p:t"),
    ];
    assert_eq!(call.unread_findings(findings), [
        "p:t: a stored record cannot be read (unknown outcome); it is kept.",
        "p:t: a stored record cannot be read (unknown outcome); it is kept.",
        "a hold Jin cannot read (bad time); it holds nothing",
        "test-name id: a stored record cannot be read (unknown outcome); it is kept.",
        "newest-name id: a stored record cannot be read (unknown outcome); it is kept.",
        "p:t: a stored record cannot be read (unknown outcome); it is kept.",
    ]);
}
