// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::{RowSource, WT};

#[test]
fn tracked_build_output_is_a_worktree_row_but_untracked_build_output_is_ignored() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("target")).unwrap();
    for name in ["target/kept.txt", "target/built.bin"] {
        std::fs::write(top.join(name), "data").unwrap();
    }
    let reads = [top.join("target/kept.txt"), top.join("target/built.bin")].into();
    let tracked = ["target/kept.txt".to_string()].into();
    let read = Evaluator::new(&top).rows_from_reads(&reads, &Default::default(), &tracked, &Default::default());
    assert_eq!(read.rows.iter().map(|row| (row.kind.as_str(), row.name.as_str())).collect::<Vec<_>>(), [(WT, "target/kept.txt")]);
    assert!(read.untracked.is_empty());
}
