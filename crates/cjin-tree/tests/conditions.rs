// codechi:test zut
use cjin_tree::{names_hash, passed_over, CommitTree};
#[test]
fn listings_include_parents_and_skip_caches() {
    let files = ["a/b".into(), "a/c".into(), "a/__pycache__/x".into()];
    let mut tree = CommitTree::from_paths(files.iter());
    let rule = |rel: &str, folder| passed_over(rel, folder, |_| false, |_| false, |_| true);
    assert_eq!(tree.list(".", rule), names_hash([("a", None)]));
    assert_eq!(tree.list("a/", rule), names_hash([("b", None), ("c", None)]));
    assert_eq!(tree.list("missing", rule), "-");
    assert_eq!(tree.state("a/b"), "-");
    tree.states.insert("a".into(), "d".into());
    assert_eq!(tree.state("a/"), "d");
}
