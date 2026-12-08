use std::io::BufReader;

use super::xml_event::XmlEvent;
use super::xml_events::xml_events;

/// The events `xml_events` gives `xml`, or its error, the same whether the file comes in whole or a byte at a time.
fn events(xml: &str) -> Result<Vec<XmlEvent>, String> {
    let read = |reader: &mut dyn std::io::BufRead| {
        let mut events = Vec::new();
        xml_events(reader, |event| events.push(event)).map(|()| events)
    };
    let whole = read(&mut xml.as_bytes());
    assert_eq!(read(&mut BufReader::with_capacity(1, xml.as_bytes())), whole, "a byte at a time: {xml}");
    whole
}

fn open(name: &str, attrs: &[(&str, &str)]) -> XmlEvent {
    XmlEvent::Open {
        name: name.to_string(),
        attrs: attrs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
    }
}

fn close(name: &str) -> XmlEvent {
    XmlEvent::Close { name: name.to_string() }
}

fn text(t: &str) -> XmlEvent {
    XmlEvent::Text(t.to_string())
}

#[test]
fn reads_elements_attributes_and_text_in_order() {
    let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<a x=\"1\">\n  <b>hi &amp; bye</b>\n  <c/>\n</a>\n";
    assert_eq!(
        events(xml),
        Ok(vec![
            open("a", &[("x", "1")]),
            open("b", &[]),
            text("hi & bye"),
            close("b"),
            open("c", &[]),
            close("c"),
            close("a"),
        ])
    );
}

#[test]
fn skips_comments_doctype_and_processing_instructions() {
    let xml = "<!DOCTYPE a>\n<!-- top -->\n<a><?pi data?><!-- in <b> --></a><!-- end -->";
    assert_eq!(events(xml), Ok(vec![open("a", &[]), close("a")]));
}

#[test]
fn cdata_becomes_text_unchanged() {
    let xml = "<a><![CDATA[x < y && <b> &amp;]]></a>";
    assert_eq!(events(xml), Ok(vec![open("a", &[]), text("x < y && <b> &amp;"), close("a")]));
}

#[test]
fn a_self_closing_root_is_a_whole_document() {
    assert_eq!(events("<testsuites/>"), Ok(vec![open("testsuites", &[]), close("testsuites")]));
}

#[test]
fn an_unclosed_tag_is_an_error() {
    assert_eq!(events("<a><b></b>"), Err("unclosed tag <a> at the end of the file (byte 10)".to_string()));
}

#[test]
fn a_mismatched_close_is_an_error() {
    assert_eq!(events("<a><b></a>"), Err("mismatched close </a> for <b> at byte 6".to_string()));
}

#[test]
fn a_close_with_nothing_open_is_an_error() {
    assert_eq!(events("</a>"), Err("close </a> with nothing open at byte 0".to_string()));
}

#[test]
fn text_after_the_root_is_an_error() {
    assert_eq!(events("<a/>junk"), Err("text outside the root element at byte 4".to_string()));
}

#[test]
fn text_before_the_root_is_an_error() {
    assert_eq!(events("junk<a/>"), Err("text outside the root element at byte 0".to_string()));
}

#[test]
fn a_second_element_after_the_root_is_an_error() {
    assert_eq!(events("<a></a>\n<b/>"), Err("a second element after the root element at byte 8".to_string()));
}

#[test]
fn no_root_element_is_an_error() {
    assert_eq!(events("<?xml version=\"1.0\"?>\n<!-- nothing -->\n"), Err("no root element".to_string()));
}

#[test]
fn unterminated_comment_cdata_and_attribute_are_errors() {
    assert_eq!(events("<a><!-- x </a>"), Err("unterminated comment at byte 3".to_string()));
    assert_eq!(events("<a><!--></a>"), Err("unterminated comment at byte 3".to_string()));
    assert_eq!(events("<a><![CDATA[x</a>"), Err("unterminated CDATA section at byte 3".to_string()));
    assert_eq!(events("<a b=\"x></a>"), Err("unterminated value of attribute b at byte 5".to_string()));
}

#[test]
fn bad_names_are_errors() {
    assert_eq!(events("<1a/>"), Err("bad element name \"1a\" at byte 0".to_string()));
    assert_eq!(events("<a></ a>"), Err("bad close tag name \" a\" at byte 3".to_string()));
}

#[test]
fn a_bad_entity_in_text_is_an_error_with_its_offset() {
    assert_eq!(events("<a>x &bogus; y</a>"), Err("unknown entity &bogus; at byte 3".to_string()));
}

#[test]
fn cdata_outside_the_root_is_an_error() {
    assert_eq!(events("<![CDATA[x]]><a/>"), Err("CDATA outside the root element at byte 0".to_string()));
}
