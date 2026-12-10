use super::module_error::module_error;

#[test]
fn module_error_reads_the_text_after_a_leading_go_module_error() {
    let rows: [(&str, Option<(&str, bool)>); 13] = [
        ("module example.com/dep: rest", Some(("rest", false))),
        ("example.com/dep@v1.2.0: rest", Some(("rest", true))),
        ("example.com/dep@v1.2.0/go.mod: rest", Some(("rest", true))),
        ("module a b: rest", None),
        ("example.com/dep: rest", None),
        ("@v1: rest", None),
        ("example.com/dep@: rest", None),
        ("no separator here", None),
        ("example.com/dep@v1.2.0 (replaced by example.com/fork@v1.2.1): rest", Some(("rest", true))),
        ("example.com/dep@v1.2.0 (replaced by ../dep): rest", Some(("rest", true))),
        ("module example.com/dep (replaced by example.com/fork@v1.2.1): rest", None),
        ("example.com/dep@v1.2.0 (replaced by ): rest", None),
        ("example.com/dep@v1.2.0 (other): rest", None),
    ];
    for (text, expected) in rows {
        assert_eq!(module_error(text), expected, "text {text:?}");
    }
}
