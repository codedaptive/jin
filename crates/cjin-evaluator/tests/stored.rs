use cjin_evaluator::Evaluator;
use cjin_rows::{Row, RowSource, DECL, OUT, PROGRAM, WT};

#[test]
fn rows_outside_the_code_keep_their_stored_hash() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("lib.py");
    std::fs::write(&file, "one").unwrap();
    let eval = Evaluator::new(tmp.path());
    let out = eval.now(OUT, &file.to_string_lossy());
    assert_ne!(out.hash, "-");
    std::fs::write(&file, "a longer two").unwrap();
    eval.forget();
    for row in [
        out,
        Row::new(PROGRAM, "/usr/bin/true", "old+x"),
        Row::new(DECL, "version:rustc -vV", "rustc 1.0"),
        Row::new(DECL, "python:py", "old environment"),
    ] {
        assert_eq!(eval.current(&row), row.hash, "{row:?}");
    }
}

#[test]
fn an_edited_worktree_file_is_still_stale() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("a.rs"), "one").unwrap();
    let eval = Evaluator::new(tmp.path());
    let row = eval.now(WT, "a.rs");
    std::fs::write(tmp.path().join("a.rs"), "two").unwrap();
    eval.forget();
    assert_ne!(eval.current(&row), row.hash);
}
