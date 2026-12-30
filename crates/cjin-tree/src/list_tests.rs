// codechi:test zut
use crate::{names_hash, CommitTree};
use std::cell::RefCell;

#[test]
fn list_filters_children_by_relative_path_and_shape() {
    let files = ["d/f", "d/.hidden/x", "d/__pycache__/y"].map(String::from);
    let tree = CommitTree::from_paths(files.iter());
    for (dir, all, expected, children) in [
        ("d", false, names_hash([("__pycache__", None), ("f", None)]),
            vec![("d/.hidden", true), ("d/__pycache__", true), ("d/f", false)]),
        ("missing", false, "-".into(), vec![]),
        ("d", true, "-".into(),
            vec![("d/.hidden", true), ("d/__pycache__", true), ("d/f", false)]),
        (".", true, "names:e3b0c44298fc1c149afbf4c8".into(), vec![("d", true)]),
    ] {
        let seen = RefCell::new(Vec::new());
        let hash = tree.list(dir, |rel, folder| {
            seen.borrow_mut().push((rel.to_owned(), folder));
            all || rel.ends_with(".hidden")
        });
        assert_eq!(hash, expected, "{dir}");
        assert_eq!(seen.into_inner(), children.into_iter().map(|(r, f)| (r.to_owned(), f)).collect::<Vec<_>>(), "{dir}");
    }
    let empty = CommitTree::from_paths([].iter());
    let listings: Vec<_> = [".", ""].into_iter().map(|dir| empty.list(dir, |_, _| false)).collect();
    assert_eq!(
        (tree.members.get(".").cloned(), tree.members.contains_key(""), listings),
        (Some(["d".to_string()].into()), false, vec!["names:e3b0c44298fc1c149afbf4c8".to_string(), "-".to_string()])
    );
}
