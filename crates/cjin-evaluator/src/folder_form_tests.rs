// codechi:test zut
use super::folder_form;

#[test]
fn only_listable_directories_take_the_names_form() {
    for (state, listing, expected) in [
        ("f", None, "f"),
        ("d", Some("names:abc"), "names:abc"),
        ("d", Some("unreadable:"), "unreadable:names:"),
        ("d", Some("-"), "-"),
        ("-", None, "-"),
    ] {
        let actual = folder_form(state.into(), || listing.expect("non-folder listed").into());
        assert_eq!(actual, expected, "{state} {listing:?}");
    }
}
