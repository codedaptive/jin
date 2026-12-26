// codechi:test zut
use super::interpreter_note;
use std::path::Path;

#[test]
fn interpreter_note_offers_per_case_only_for_an_unlisted_test_file() {
    let mut failed = Vec::new();
    for (label, ids, file, per_case, expected) in [
        ("not listed", &["p:test"][..], "test.py", &[][..], "/usr/bin/python3 (inputs not known): results cover every tracked file for p:test. To widen only the test that starts it, set [feedback] per_case = [\"test.py\"]."),
        ("batch, not listed", &["p:test", "p:other"][..], "test.py", &[][..], "/usr/bin/python3 (inputs not known): results cover every tracked file for p:test, p:other. To widen only the test that starts it, set [feedback] per_case = [\"test.py\"]."),
        ("listed", &["p:test"][..], "test.py", &["test.py"][..], "/usr/bin/python3 (inputs not known): results cover every tracked file for p:test"),
        ("another file listed", &["p:test"][..], "test.py", &["other.py"][..], "/usr/bin/python3 (inputs not known): results cover every tracked file for p:test. To widen only the test that starts it, set [feedback] per_case = [\"test.py\"]."),
        ("folder file", &["p:test"][..], "a/src/", &[][..], "/usr/bin/python3 (inputs not known): results cover every tracked file for p:test"),
    ] {
        let ids: Vec<String> = ids.iter().map(|id| (*id).into()).collect();
        let per_case: Vec<String> = per_case.iter().map(|file| (*file).into()).collect();
        let actual = interpreter_note(Path::new("/usr/bin/python3"), &ids, file, &per_case);
        if actual != expected {
            failed.push((label, actual, expected));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
