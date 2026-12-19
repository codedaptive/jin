#[test]
fn full_set_names_the_unavailable_source() {
    for (reason, store, ting, expected) in [
        ("deadline", true, None, "full set, store not used: deadline"),
        ("offline", false, None, "full set, Ting not used: offline"),
        ("deadline", true, Some("offline"), "full set, Ting not used: offline. full set, store not used: deadline"),
    ] {
        assert_eq!(super::full_set(reason, store, ting), expected, "{reason}");
    }
}
