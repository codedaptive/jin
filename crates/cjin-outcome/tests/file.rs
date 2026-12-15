// codechi:test zut
use cjin_outcome::cargo_file;

#[test]
fn incomplete_duplicate_and_crashed_harnesses_cannot_answer() {
    let output = "test a ... ok\ntest b ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;";
    assert!(cargo_file(Some(0), output, &["a", "b"]).is_some());
    assert!(cargo_file(None, output, &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("test b", "test a"), &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), &output.replace("2 passed", "1 passed"), &["a", "b"]).is_none());
    assert!(cargo_file(Some(0), output, &["a", "c"]).is_none());
}
