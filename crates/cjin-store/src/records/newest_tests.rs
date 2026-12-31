// codechi:test zut
use super::Newest::{Unusable, Usable};

#[test]
fn equality_distinguishes_keys_and_usability() {
    for (newest, other, equal) in [
        (Usable("a".into()), Usable("a".into()), true),
        (Usable("a".into()), Usable("b".into()), false),
        (Unusable("a".into()), Unusable("a".into()), true),
        (Unusable("a".into()), Usable("a".into()), false),
        (Unusable("a".into()), Unusable("b".into()), false),
    ] {
        assert_eq!(newest == other, equal, "{newest:?}, {other:?}");
    }
}

#[test]
fn usable_gives_the_key_only_when_usable() {
    for (newest, want) in [(Usable("k1".into()), Some("k1")), (Unusable("k2".into()), None)] {
        assert_eq!(newest.usable(), want, "{newest:?}");
    }
}
