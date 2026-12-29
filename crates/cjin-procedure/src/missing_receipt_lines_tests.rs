use super::{missing_receipt_lines, Unread, UnreadKind};

#[test]
fn only_receipts_for_the_exact_node_level_and_code_are_named() {
    let unread = [
        (UnreadKind::Receipt, "zone:a zut abc", "missing digest"),
        (UnreadKind::Receipt, "zone:b zut abc", "other node"),
        (UnreadKind::Receipt, "zone:a zit abc", "other level"),
        (UnreadKind::Receipt, "zone:a zut abcd", "other code"),
        (UnreadKind::CallRecord, "zone:a zut abc", "other kind"),
    ].map(|(kind, name, reason)| Unread { kind, name: name.into(), reason: reason.into() });
    assert_eq!(missing_receipt_lines("zone:a", "zut", "abc", &unread), [
        "zone:a: a stored record cannot be read (missing digest); it is missing, so zone:a is not proven.",
    ]);
    assert!(missing_receipt_lines("zone:a", "zut", "abc", &unread[1..]).is_empty());
}
