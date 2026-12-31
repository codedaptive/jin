// codechi:test zut
use crate::incomplete_index::incomplete_index;

#[test]
fn incomplete_index_reason() {
    for (text, expected) in [
        (r#"{"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index"}]}}"#, true),
        (r#"{"completeness":{"reasons":[{"kind":"gap"},{"kind":"incomplete-index"}]}}"#, true),
        (r#"{"completeness":{"complete":false,"reasons":[{"kind":"gap"}]}}"#, false),
        (r#"{"completeness":{"complete":true,"reasons":[{"kind":"incomplete-index"}]}}"#, false),
        ("not JSON", false),
    ] {
        assert_eq!(incomplete_index(text), expected, "{text}");
    }
}
