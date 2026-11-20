use super::close_index::close_index;
use super::xml_event::XmlEvent;

fn open(name: &str) -> XmlEvent {
    XmlEvent::Open { name: name.to_string(), attrs: Vec::new() }
}

fn close(name: &str) -> XmlEvent {
    XmlEvent::Close { name: name.to_string() }
}

#[test]
fn finds_the_matching_close_past_nested_elements() {
    // 0 <a> 1 <b> 2 text 3 </b> 4 <b> 5 </b> 6 </a> 7 <c> 8 </c>
    let events = vec![
        open("a"),
        open("b"),
        XmlEvent::Text("t".to_string()),
        close("b"),
        open("b"),
        close("b"),
        close("a"),
        open("c"),
        close("c"),
    ];
    assert_eq!(close_index(&events, 0), 6);
    assert_eq!(close_index(&events, 1), 3);
    assert_eq!(close_index(&events, 4), 5);
    assert_eq!(close_index(&events, 7), 8);
}

#[test]
fn gives_the_length_when_the_close_is_missing() {
    let events = vec![open("a"), open("b"), close("b")];
    assert_eq!(close_index(&events, 0), 3);
}
