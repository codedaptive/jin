use crate::read_counts::PARSES;
use crate::{CheckFile, CheckIndex};

#[test]
fn parsed_parses_a_file_once_and_leaves_the_others_unparsed() {
    let files = [
        CheckFile { path: "jin.toml".into(), text: "[[check]]\nid = \"a\"\n".into() },
        CheckFile { path: "x/jin.toml".into(), text: "[[check]]\nid = \"b\"\n".into() },
    ];
    let index = CheckIndex::new(&files);
    let parses = PARSES.with(|n| n.get());
    assert_eq!(index.parsed(1).ids.get(&(2, 6)), Some(&0));
    assert_eq!(index.parsed(1).ids.len(), 1);
    assert_eq!(PARSES.with(|n| n.get()) - parses, 1);
    assert!(index.parsed[0].get().is_none());
}
