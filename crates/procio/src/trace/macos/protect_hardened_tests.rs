// codechi:test zut
use super::protect_hardened::protect_hardened;
use crate::{Unseen, UnseenWhy::{NotInjected, Protected, ReadLost}};
use std::path::Path;

#[test]
fn only_hardened_injection_losses_become_protected_in_first_seen_order() {
    let hard = |why| Unseen { program: "/hard".into(), why };
    let plain = || Unseen { program: "/plain".into(), why: NotInjected };
    for (input, expected) in [
        (vec![hard(NotInjected)], vec![hard(Protected)]),
        (vec![plain()], vec![plain()]),
        (vec![hard(ReadLost)], vec![hard(ReadLost)]),
        (
            vec![hard(Protected), plain(), hard(NotInjected), hard(ReadLost)],
            vec![hard(Protected), plain(), hard(ReadLost)],
        ),
    ] {
        assert_eq!(protect_hardened(input, |path| path == Path::new("/hard")), expected);
    }
}
