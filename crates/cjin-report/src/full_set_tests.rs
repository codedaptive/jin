#[test]
fn full_set_names_the_unavailable_source() {
    for (reason, store, expected) in [
        ("deadline", true, "full set, store not used: deadline"),
        ("offline", false, "full set, Ting not used: offline"),
    ] {
        assert_eq!(super::full_set(reason, store), expected, "{reason}");
    }
}
