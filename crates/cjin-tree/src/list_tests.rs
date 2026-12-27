// codechi:test zut
use crate::{names_hash, CommitTree};
use std::cell::RefCell;

#[test]
fn list_filters_children_by_relative_path_and_shape() {
    let files = ["d/f", "d/.hidden/x", "d/__pycache__/y"].map(String::from);
    let tree = CommitTree::from_paths(files.iter());
    for (dir, expected, children) in [
        ("d", names_hash([("__pycache__", None), ("f", None)]),
            vec![("d/.hidden", true), ("d/__pycache__", true), ("d/f", false)]),
        ("missing", "-".into(), vec![]),
    ] {
        let seen = RefCell::new(Vec::new());
        let hash = tree.list(dir, |rel, folder| {
            seen.borrow_mut().push((rel.to_owned(), folder));
            rel.ends_with(".hidden")
        });
        assert_eq!(hash, expected, "{dir}");
        assert_eq!(seen.into_inner(), children.into_iter().map(|(r, f)| (r.to_owned(), f)).collect::<Vec<_>>(), "{dir}");
    }
}
