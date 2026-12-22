// codechi:test zut
use crate::TingError;

#[test]
fn fmt() {
    for (error, expected) in [(
        TingError::NothingIndexedUnder("src/x y".into()),
        "Ting has nothing indexed under src/x y.",
    )] {
        assert_eq!(error.to_string(), expected);
    }
}
