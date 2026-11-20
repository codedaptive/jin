use super::decode_entities::decode_entities;

#[test]
fn text_with_no_reference_comes_back_unchanged() {
    assert_eq!(decode_entities("expected 1, got 2"), Ok("expected 1, got 2".to_string()));
}

#[test]
fn the_five_named_references_decode() {
    assert_eq!(decode_entities("&lt;a&gt; &amp; &quot;b&quot; &apos;c&apos;"), Ok("<a> & \"b\" 'c'".to_string()));
}

#[test]
fn decimal_and_hex_references_decode() {
    assert_eq!(decode_entities("&#65;&#x42;&#x263A;"), Ok("AB\u{263A}".to_string()));
}

#[test]
fn an_unknown_named_reference_is_an_error_naming_it() {
    assert_eq!(decode_entities("a &nbsp; b"), Err("unknown entity &nbsp;".to_string()));
}

#[test]
fn a_bare_ampersand_is_an_error() {
    let err = decode_entities("fish & chips").unwrap_err();
    assert!(err.starts_with("a '&' with no ';' after it"), "{err}");
}

#[test]
fn a_reference_that_is_no_character_is_an_error() {
    assert_eq!(decode_entities("&#xD800;"), Err("unknown entity &#xD800;".to_string()));
    assert_eq!(decode_entities("&#0;"), Err("unknown entity &#0;".to_string()));
    assert_eq!(decode_entities("&#x;"), Err("unknown entity &#x;".to_string()));
    assert_eq!(decode_entities("&#+65;"), Err("unknown entity &#+65;".to_string()));
    assert_eq!(decode_entities("&#12a;"), Err("unknown entity &#12a;".to_string()));
}

#[test]
fn a_decoded_ampersand_is_not_decoded_again() {
    assert_eq!(decode_entities("&amp;lt;"), Ok("&lt;".to_string()));
}
