use super::open_tag::OpenTag;
use super::scan_open_tag::scan_open_tag;

fn tag(name: &str, attrs: &[(&str, &str)], self_closing: bool, end: usize) -> OpenTag {
    OpenTag {
        name: name.to_string(),
        attrs: attrs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        self_closing,
        end,
    }
}

#[test]
fn reads_a_bare_tag() {
    assert_eq!(scan_open_tag("<testsuite>x", 0), Ok(tag("testsuite", &[], false, 11)));
}

#[test]
fn reads_attributes_in_order() {
    let text = r#"ab<testcase name="t1" classname='C'  time="0.1">"#;
    assert_eq!(
        scan_open_tag(&text[2..], 2),
        Ok(tag("testcase", &[("name", "t1"), ("classname", "C"), ("time", "0.1")], false, 48))
    );
}

#[test]
fn reads_a_self_closing_tag_with_and_without_space() {
    assert_eq!(scan_open_tag("<skipped/>", 0), Ok(tag("skipped", &[], true, 10)));
    assert_eq!(scan_open_tag(r#"<a b="1" />"#, 0), Ok(tag("a", &[("b", "1")], true, 11)));
}

#[test]
fn a_tag_cut_off_is_unclosed() {
    assert_eq!(scan_open_tag(r#"<testcase name="a""#, 0), Err("unclosed tag <testcase> at byte 0".to_string()));
    assert_eq!(scan_open_tag("<testcase", 0), Err("unclosed tag <testcase> at byte 0".to_string()));
    assert_eq!(scan_open_tag("<a <b>", 0), Err("unclosed tag <a> at byte 0".to_string()));
}

#[test]
fn a_bad_element_name_is_an_error() {
    assert_eq!(scan_open_tag("< a>", 0), Err("bad element name \"\" at byte 0".to_string()));
    assert_eq!(scan_open_tag("<1a>", 0), Err("bad element name \"1a\" at byte 0".to_string()));
}

#[test]
fn attributes_with_no_space_between_are_an_error() {
    assert_eq!(
        scan_open_tag(r#"<a b="1"c="2">"#, 0),
        Err("no space before an attribute in <a> at byte 8".to_string())
    );
}
