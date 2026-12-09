use crate::CoverError;

#[test]
fn is_read_failure_and_is_no_package_say_which_constructor_made_the_error() {
    let rows = [
        ("read_failure", CoverError::read_failure("refused".into()), (true, false)),
        ("unresolved", CoverError::unresolved("no such package".into()), (false, false)),
        ("no_package", CoverError::no_package("no such package".into()), (false, true)),
    ];
    for (name, error, expected) in rows {
        assert_eq!((error.is_read_failure(), error.is_no_package()), expected, "{name}");
    }
}
