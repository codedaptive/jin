use super::Newest::{Unusable, Usable};

#[test]
fn key_gives_the_key_for_both_variants() {
    for (newest, want) in [(Usable("a".into()), "a"), (Unusable("b".into()), "b")] {
        assert_eq!(newest.key(), want, "{newest:?}");
    }
}
