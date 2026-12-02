use crate::CoverError;

#[test]
fn prints_the_message_as_it_is() {
    let read = "crates/app/Cargo.toml could not be read (refused)";
    let unresolved = "no Cargo.toml git sees has a package named `gone`";
    let rows = [
        (CoverError::read_failure(read.into()), "crates/app/Cargo.toml could not be read (refused)"),
        (CoverError::unresolved(unresolved.into()), "no Cargo.toml git sees has a package named `gone`"),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected);
    }
}
