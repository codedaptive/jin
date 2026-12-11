use crate::{CheckFile, CheckIndex, Receipts};

type Row<'a> = (&'a str, Vec<(&'a str, &'a str)>, Receipts);

#[test]
fn receipts_reads_the_top_jin_toml_only() {
    let rows: [Row<'_>; 7] = [
        ("top local", vec![("jin.toml", "receipts = \"local\"\n")], Receipts::Local),
        ("top shared", vec![("jin.toml", "receipts = \"shared\"\n")], Receipts::Shared),
        ("absent", vec![("jin.toml", "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n")], Receipts::Shared),
        ("top invalid", vec![("jin.toml", "receipts = \"remote\"\n")], Receipts::Shared),
        ("nested only", vec![("jin.toml", ""), ("x/jin.toml", "receipts = \"local\"\n")], Receipts::Shared),
        ("no top file", vec![("a/jin.toml", "receipts = \"local\"\n")], Receipts::Shared),
        ("top not toml", vec![("jin.toml", "receipts = \"local\n")], Receipts::Shared),
    ];
    for (name, files, expected) in rows {
        let files: Vec<CheckFile> =
            files.into_iter().map(|(path, text)| CheckFile { path: path.into(), text: text.into() }).collect();
        assert_eq!(CheckIndex::new(&files).receipts(), expected, "{name}");
    }
}
