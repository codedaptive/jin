use super::*;

#[test]
fn keys() {
    assert_eq!(folder_key(Path::new("")), "e3b0c44298fc1c14");
    #[cfg(unix)]
    for path in ["/", "/./"] {
        assert_eq!(folder_key(Path::new(path)), "8a5edab282632443", "{path}");
    }
}
