// codechi:test zut
use super::Newest::{Unusable, Usable};

#[test]
fn equality_distinguishes_keys_and_usability() {
    let newest = Usable("a".into());
    for (other, equal) in [(Usable("a".into()), true), (Usable("b".into()), false), (Unusable, false)] {
        assert_eq!(newest == other, equal, "{other:?}");
    }
}

#[test]
fn usable_gives_the_key_only_when_usable() {
    for (newest, want) in [(Usable("k1".into()), Some("k1")), (Unusable, None)] {
        assert_eq!(newest.usable(), want, "{newest:?}");
    }
}
