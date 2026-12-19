use super::Newest::{Unusable, Usable};

#[test]
fn equality_distinguishes_keys_and_usability() {
    let newest = Usable("a".into());
    for (other, equal) in [(Usable("a".into()), true), (Usable("b".into()), false), (Unusable, false)] {
        assert_eq!(newest == other, equal, "{other:?}");
    }
}
