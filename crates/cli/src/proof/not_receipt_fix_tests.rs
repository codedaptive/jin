use super::not_receipt_fix;

#[test]
fn not_receipt_fix_names_each_file_and_says_it_or_them() {
    let rows: [(&[&str], &str); 3] = [
        (&["validation/jin/demo/x.json"], "remove validation/jin/demo/x.json, or restore it from history"),
        (
            &["validation/jin/demo/a.json", "validation/jin/unit/b.json"],
            "remove validation/jin/demo/a.json, validation/jin/unit/b.json, or restore them from history",
        ),
        (
            &["validation/jin/demo/a b.json", "validation/jin/unit/b.json"],
            "remove 'validation/jin/demo/a b.json', validation/jin/unit/b.json, or restore them from history",
        ),
    ];
    for (files, want) in rows {
        let files: Vec<String> = files.iter().map(|f| f.to_string()).collect();
        assert_eq!(not_receipt_fix(&files), want, "{files:?}");
    }
}
