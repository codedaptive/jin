// codechi:test zut
use crate::CommitTree;

#[test]
fn is_folder_is_true_only_for_a_folder_of_the_tree() {
    let tree = CommitTree::from_paths(["d/f", "d/e/g"].map(String::from).iter());
    for (rel, expected) in [
        ("d", true),
        ("d/", true),
        ("d/e", true),
        ("d/f", false),
        ("x", false),
        (".", true),
        ("", false),
    ] {
        assert_eq!(tree.is_folder(rel), expected, "{rel}");
    }
}
