use crate::CoverError;

#[test]
fn is_read_failure_says_which_constructor_made_the_error() {
    let rows = [
        ("read_failure", CoverError::read_failure("refused".into()), true),
        ("unresolved", CoverError::unresolved("no such package".into()), false),
    ];
    for (name, error, expected) in rows {
        assert_eq!(error.is_read_failure(), expected, "{name}");
    }
}
