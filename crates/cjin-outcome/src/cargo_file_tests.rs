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
    let both = "test a ... ok\ntest b ... ok\ntest result: ok. 2 passed; 0 failed";
    for (row, code, output, want) in [
        ("both pass", Some(0), pass, Some(Ok(vec![("pass", "test a ... pass"), ("pass", "test b ... pass")]))),
        ("a fails", Some(101), fail, Some(Ok(vec![("fail", "boom\n\n"), ("pass", "test b ... pass")]))),
        ("a has no status", Some(0), none, None),
        ("every entry ok, exit 101", Some(101), both, Some(Err("101"))),
    ] {
        let actual = cargo_file(code, output, &["a", "b"]);
        match want {
            Some(Err(exit)) => {
                let why = actual.unwrap().unwrap_err();
                assert!(why.contains(exit), "{row}: {why}");
                assert_eq!(why.matches("2 passed").count(), 2, "{row}: {why}");
                assert_eq!(why.matches("0 failed").count(), 2, "{row}: {why}");
            }
            Some(Ok(rows)) => assert_eq!(actual, Some(Ok(rows.into_iter().map(|(o, t)| (o.into(), t.into())).collect())), "{row}"),
            None => assert_eq!(actual, None, "{row}"),
        }
    }
}
