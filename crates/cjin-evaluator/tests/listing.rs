// codechi:test zut
use cjin_evaluator::Evaluator;
use cjin_rows::{RowSource, LIST};
use cjin_tree::CommitTree;

#[test]
fn only_the_owners_listing_ignores_its_untracked_leftover() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let dir = top.join("data");
    let output = dir.join("kept");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(&output, "output").unwrap();
    let files = ["data/input".into(), "data/kept".into(), "data/other".into()];
    let before = Evaluator::with_visible(&top, CommitTree::from_paths(files[..1].iter()), &Default::default());
    let read = before.rows_from_reads(&[dir.clone(), output.clone()].into(), &[(dir, LIST)].into(),
        &Default::default(), &Default::default(), &[output].into());
    assert_eq!(read.rows.len(), 1);
    let row = &read.rows[0];
    let after = |n, tracked| Evaluator::with_visible(&top, CommitTree::from_paths(files[..n].iter()), &tracked);
    let live = after(2, Default::default());
    assert_eq!(live.current(row), row.hash);
    assert_ne!(live.now(LIST, "data"), before.now(LIST, "data"));
    assert_ne!(after(3, Default::default()).current(row), row.hash);
    assert_ne!(after(2, [files[1].clone()].into()).current(row), row.hash);
    assert_eq!(Evaluator::at_commit(&top, CommitTree::from_paths(files[..1].iter())).current(row), row.hash);
}
