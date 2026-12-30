// codechi:test zut

use std::ffi::OsString;
use std::io::ErrorKind::InvalidData;

#[test]
fn name_text_refuses_a_name_that_is_not_clean_text() {
    for (case, name, expected) in [
        ("plain", OsString::from("a"), Ok("a".to_string())),
        ("replacement character", OsString::from("x\u{fffd}"), Err(InvalidData)),
        #[cfg(unix)]
        ("not utf-8", std::os::unix::ffi::OsStringExt::from_vec(vec![b'x', 0xff]), Err(InvalidData)),
    ] {
        assert_eq!(super::name_text(name).map_err(|error| error.kind()), expected, "{case}");
    }
}
