use super::checkout_state::checkout_state;
use crate::InputState;

#[test]
fn checkout_state_cases() {
    for (commit, changes, digest) in [
        ("", &b""[..], "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ("0123456789abcdef", &b"abc"[..], "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
    ] {
        assert_eq!(checkout_state(commit.into(), changes), InputState::Checkout {
            commit: commit.into(), changes_digest: digest.into(),
        }, "commit {commit:?}");
    }
}
