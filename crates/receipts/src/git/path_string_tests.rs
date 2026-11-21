use super::path_string;
use crate::entries::EntriesError;

#[test]
fn utf8_bytes_are_the_path() {
    assert_eq!(path_string("src/é a.rs".as_bytes()), Ok("src/é a.rs".to_owned()));
}

#[test]
fn non_utf8_bytes_are_an_error_with_the_lossy_path() {
    assert_eq!(path_string(b"src/a\xff.rs"), Err(EntriesError::NotUtf8Path("src/a\u{fffd}.rs".into())));
}
