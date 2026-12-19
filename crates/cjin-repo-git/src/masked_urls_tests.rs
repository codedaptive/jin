// codechi:test zut
use crate::masked_urls::masked_urls;

#[test]
fn masks_each_url_user_part() {
    for (text, expected) in [
        ("https://user:pw@host/x", "https://***@host/x"),
        ("https://host/x", "https://host/x"),
        ("https://one@a/x and ssh://two@b/y", "https://***@a/x and ssh://***@b/y"),
        ("https://user:pa/ss@host/x", "https://***@host/x"),
        ("https://user:pa://ss@host/x", "https://user:pa://***@host/x"),
        ("user@host", "user@host"),
    ] {
        assert_eq!(masked_urls(text), expected, "{text}");
    }
}
