// codechi:test zit
use super::RowsOnce;
use cjin_rows::RowSource;

#[test]
fn outside_walk_and_passed_over_answer_through_rows_once() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let top = root.join("repo");
    let ext = root.join("ext");
    std::fs::create_dir_all(&top).unwrap();
    std::fs::create_dir_all(&ext).unwrap();
    std::fs::write(ext.join("a.bin"), b"a\n").unwrap();
    let evaluator = cjin_evaluator::Evaluator::new(&top)
        .excluding(top.join("jin-state"))
        .with_outside(&[ext.to_string_lossy().into_owned()], None);
    let once = RowsOnce::new(evaluator);
    let name = |file: &str| ext.join(file).to_string_lossy().into_owned();
    let mut failed = Vec::new();
    let first = once.outside_files();
    if first != vec![name("a.bin")] {
        failed.push(format!("outside_files at set-up: {first:?}"));
    }
    std::fs::write(ext.join("b.bin"), b"b\n").unwrap();
    once.walk_outside_again();
    let walked = once.outside_files();
    if walked != vec![name("a.bin"), name("b.bin")] {
        failed.push(format!("outside_files after walk_outside_again: {walked:?}"));
    }
    for (rel, expected) in [("jin-state/x", true), ("target/x", true), ("src/a.rs", false)] {
        let actual = once.passed_over(rel);
        if actual != expected {
            failed.push(format!("passed_over {rel}: expected {expected}, got {actual}"));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
