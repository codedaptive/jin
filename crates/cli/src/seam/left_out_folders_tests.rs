use crate::seam::left_out_folders::left_out_folders;

type Entries<'a> = Vec<(&'a str, Vec<&'a str>)>;
type Row<'a> = (&'a str, Entries<'a>, Vec<&'a str>, Entries<'a>);

#[test]
fn left_out_folders_names_topmost_wholly_taken_folders() {
    let rows: Vec<Row> = vec![
        ("whole folder", vec![("lib/a", vec!["check"]), ("lib/b", vec!["check"])], vec!["lib/b", "lib/a", "lib/b"], vec![("lib", vec!["check"])]),
        ("nested topmost", vec![("a/b/x", vec!["c"]), ("a/b/y", vec!["c"]), ("a/z", vec!["c"])], vec!["a/b/x", "a/b/y", "a/z"], vec![("a", vec!["c"])]),
        ("checked out sibling", vec![("a/b/x", vec!["c"]), ("a/b/y", vec!["c"]), ("a/z", vec!["c"])], vec!["a/b/x", "a/b/y", "a/z", "a/keep"], vec![("a/b", vec!["c"]), ("a/z", vec!["c"])]),
        ("root files", vec![("a.txt", vec!["c"]), ("b.txt", vec!["c"])], vec!["a.txt", "b.txt"], vec![("a.txt", vec!["c"]), ("b.txt", vec!["c"])]),
        ("validation boundary", vec![("validation/jin/1.json", vec!["c"]), ("validation/jin/2.json", vec!["c"])], vec!["validation/jin/1.json", "validation/jin/2.json"], vec![("validation/jin", vec!["c"])]),
        ("id union", vec![("a/x", vec!["b"]), ("a/y", vec!["b", "c"])], vec!["a/x", "a/y"], vec![("a", vec!["b", "c"])]),
        ("prefix boundary", vec![("a/x", vec!["c"])], vec!["ab/keep", "a/x"], vec![("a", vec!["c"])]),
        ("empty", vec![], vec!["a/x"], vec![]),
    ];
    let entries = |items: Entries<'_>| items.into_iter().map(|(path, ids)| {
        (path.to_string(), ids.into_iter().map(str::to_string).collect())
    }).collect();
    let mut failures = Vec::new();
    for (name, taken, tracked, expected) in rows {
        let tracked: Vec<String> = tracked.into_iter().map(str::to_string).collect();
        let expected = entries(expected);
        let actual = left_out_folders(entries(taken), &tracked);
        if actual != expected { failures.push(format!("{name}: got {actual:?}, expected {expected:?}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
