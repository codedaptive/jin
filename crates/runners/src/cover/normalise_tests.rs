use std::path::Path;

use super::normalise::normalise;

#[cfg(unix)]
#[test]
fn normalise_folds_dots_lexically() {
    let rows = [
        ("/repo/./sub/../install.sh", "/repo/install.sh"),
        ("/repo/sub/./a/../../b", "/repo/b"),
        ("/../x", "/x"),
        ("a/../../b", "../b"),
        ("../../c", "../../c"),
        ("./a/./b/", "a/b"),
    ];
    for (given, expected) in rows {
        assert_eq!(normalise(Path::new(given)), Path::new(expected), "{given}");
    }
}
