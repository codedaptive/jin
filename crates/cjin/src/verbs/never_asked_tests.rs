// codechi:test zut
use super::never_asked::NeverAsked;
use cjin_ting::{Ting, TingError};

#[test]
fn proven_rejects_ting_questions() {
    for (method, error) in [
        ("test_files", NeverAsked.test_files().err()),
        ("reach", NeverAsked.reach(&[]).err()),
        ("passage", NeverAsked.passage("test", &[]).err()),
    ] {
        assert_eq!(error, Some(TingError::Other("proven asks Ting nothing".into())), "{method}");
    }
}
