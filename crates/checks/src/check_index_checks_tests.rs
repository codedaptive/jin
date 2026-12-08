use crate::{CheckFile, CheckIndex, Problem};

#[test]
fn checks_reads_every_file_and_names_an_id_used_again() {
    let files = [
        CheckFile { path: "jin.toml".into(), text: "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n".into() },
        CheckFile { path: "x/jin.toml".into(), text: "[[check]]\nid = \"A\"\nrun = \"cargo test\"\n".into() },
    ];
    let checked = CheckIndex::new(&files).checks(&|_| false);
    let found: Vec<_> = checked.checks.iter().map(|c| (c.id.as_str(), c.file.as_str(), c.line, c.col)).collect();
    assert_eq!(found, vec![("a", "jin.toml", 2, 6)]);
    let duplicate = Problem {
        file: "x/jin.toml".into(),
        line: 2,
        col: 6,
        what: "the id `A` is used twice: here and at jin.toml:2:6".into(),
        fix: "give each check its own id".into(),
    };
    assert_eq!(checked.problems, vec![duplicate]);
}
