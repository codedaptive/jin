// codechi:test zut
use cjin_tree::{listing_hash, CommitTree};
#[test]
fn listings_include_parents_and_skip_caches() {
    let files = ["a/b".into(), "a/c".into(), "a/__pycache__/x".into()];
    let mut tree = CommitTree::from_paths(files.iter());
    assert_eq!(tree.list("."), listing_hash(["a".into()].iter()));
    assert_eq!(tree.list("a/"), listing_hash(["b".into(), "c".into()].iter()));
    assert_eq!(tree.list("missing"), "-");
    assert_eq!(tree.state("a/b"), "-");
    tree.states.insert("a".into(), "d".into());
    assert_eq!(tree.state("a/"), "d");
}
