// codechi:test zut
use super::cargo_file;

#[test]
fn own_output_before_each_status_keeps_libtests_words() {
    let pass = "\nrunning 2 tests\ntest a ... skipped: needs git\nok\ntest b ... own textok\n\n\
                test result: ok. 2 passed; 0 failed; 0 ignored\n";
    let fail = "\nrunning 2 tests\ntest a ... skipped: needs git\nFAILED\ntest b ... ok\n\nfailures:\n\n\
                ---- a stdout ----\nboom\n\nfailures:\n    a\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n";
    let none = "\nrunning 2 tests\ntest a ... skipped: needs git\ntest b ... ok\n\n\
                test result: ok. 2 passed; 0 failed; 0 ignored\n";
    for (row, code, output, want) in [
        ("both pass", Some(0), pass, Some(vec![("pass", "test a ... pass"), ("pass", "test b ... pass")])),
        ("a fails", Some(101), fail, Some(vec![("fail", "boom\n\n"), ("pass", "test b ... pass")])),
        ("a has no status", Some(0), none, None),
    ] {
        let want = want.map(|rows| rows.into_iter().map(|(o, t)| (o.to_owned(), t.to_owned())).collect::<Vec<_>>());
        assert_eq!(cargo_file(code, output, &["a", "b"]), want, "{row}");
    }
}
