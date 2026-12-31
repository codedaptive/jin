// codechi:test zut
use super::exe_digest;
use std::io;

struct Broken;

impl io::Read for Broken {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied"))
    }
}

#[test]
fn exe_digest_is_the_first_twelve_bytes_of_the_sha256() {
    let long = vec![b'a'; 200_000];
    for (what, bytes, expected) in [
        ("empty", &b""[..], "exe-e3b0c44298fc1c149afbf4c8"),
        ("abc", &b"abc"[..], "exe-ba7816bf8f01cfea414140de"),
    ] {
        assert_eq!(exe_digest(bytes).unwrap(), expected, "{what}");
    }
    assert_ne!(exe_digest(&long[..]).unwrap(), exe_digest(&long[..199_999]).unwrap(), "past one buffer");
    assert_eq!(exe_digest(Broken).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
}
