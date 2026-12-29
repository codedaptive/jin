use super::owner_words;

#[test]
fn names_owners_in_their_link_scope() {
    let mut failed = Vec::new();
    for (scope, owner, expected) in [
        ("build_writes", "build:cargo:a", "the build writes of build:cargo:a"),
        ("group", "build:cargo:a", "the cargo build inputs of a"),
        ("group", "build:swift:A,B", "the swift build inputs of A,B"),
        ("group", "build:cargo:startup", "the cargo build inputs of startup"),
        ("group", "build:py", "the py build inputs"),
        ("group", "build:startup", "the startup build inputs"),
        ("group", "build:", "build:"),
        ("group", "py:startup", "the startup inputs of py"),
        ("group", "py:root:startup", "the startup inputs of py:root"),
        ("group", "py:other:startup", "the startup inputs of py:other"),
        ("group", "startup:py", "the startup inputs of py"),
        ("group", "startup:startup", "the startup inputs of startup"),
        ("group", "startup:", "startup:"),
        ("group", "startup:py:other", "startup:py:other"),
        ("inventory", "startup:py", "the startup listing of py"),
        ("test", "startup:py", "startup:py"),
        ("inventory", "py:a", "the py listing of a"),
        ("inventory", "py:a:b", "the py listing of a:b"),
        ("inventory", "x:startup", "the x listing of startup"),
        ("test", "py:a", "py:a"),
        ("group", "g", "g"),
        ("group", "build:cargo:", "build:cargo:"),
        ("group", "build:swift:", "build:swift:"),
        ("group", ":startup", ":startup"),
        ("inventory", "nocolon", "nocolon"),
        ("inventory", ":a", ":a"),
        ("inventory", "py:", "py:"),
    ] {
        let actual = owner_words(scope, owner);
        if actual != expected {
            failed.push(format!("{scope} {owner:?}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
