use crate::line_indexes::LINE_INDEXES;
use crate::parses::PARSES;
use crate::{CheckFile, CheckIndex};

#[test]
fn new_parses_nothing() {
    let files = [CheckFile { path: "jin.toml".into(), text: "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n".into() }];
    let (parses, indexes) = (PARSES.with(|n| n.get()), LINE_INDEXES.with(|n| n.get()));
    CheckIndex::new(&files);
    assert_eq!((PARSES.with(|n| n.get()) - parses, LINE_INDEXES.with(|n| n.get()) - indexes), (0, 0));
}
