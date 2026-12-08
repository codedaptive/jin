use crate::{CheckFile, CheckIndex};

const TEXT: &str = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\ncovers = [\"é/x\", \"src\"]\n\
    [[check]]\nid = \"b\"\nrun = \"cargo test\"\ncovers = [ \"lib\" ]\n";

#[test]
fn cover_positions_answers_each_check_from_one_index() {
    let files = [CheckFile { path: "jin.toml".into(), text: TEXT.into() }];
    let index = CheckIndex::new(&files);
    let checked = index.checks(&|_| false);
    assert_eq!(checked.problems, Vec::new());
    let positions: Vec<_> = checked.checks.iter().map(|check| index.cover_positions(check)).collect();
    // `é` is one character, so `"src"` opens at column 18, not its byte column 19.
    assert_eq!(positions, vec![vec![(4, 11), (4, 18)], vec![(8, 12)]]);
}
