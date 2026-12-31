use crate::env_digest;

#[test]
fn a_value_is_its_sha256_and_unset_is_its_own_marker() {
    for (value, digest) in [
        (Some(&b"abc"[..]), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        (Some(&b""[..]), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        (None, "unset"),
    ] {
        assert_eq!(env_digest(value), digest, "{value:?}");
    }
}
