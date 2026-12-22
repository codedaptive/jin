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
    let mut failures = Vec::new();
    for (row, code, output, want) in [
        ("both pass", Some(0), pass, Some(vec![("pass", "test a ... pass"), ("pass", "test b ... pass")])),
        ("a fails", Some(101), fail, Some(vec![("fail", "boom\n\n"), ("pass", "test b ... pass")])),
        ("a has no status", Some(0), none, None),
        ("conflicting direct statuses", Some(101), "\nrunning 2 tests\ntest j ... ok\nFAILED\ntest k ... FAILED\nok\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n", None),
        ("stray statuses after failures", Some(101), "\nrunning 3 tests\ntest s ... ignored\ntest t ... x ok\ntest c ... y FAILED\nfailures:\nz ok\nw FAILED\n\ntest result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out\n", None),
        ("bare ignored status", Some(0), "\nrunning 1 test\ntest t ... \nignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out\n", Some(vec![("skipped", "test t ... ignored")])),
    ] {
        let want = want.map(|rows| rows.into_iter().map(|(o, t)| (o.to_owned(), t.to_owned())).collect::<Vec<_>>());
        let names: &[&str] = match row {
            "stray statuses after failures" => &["s", "t", "c"],
            "conflicting direct statuses" => &["j", "k"],
            "bare ignored status" => &["t"],
            _ => &["a", "b"],
        };
        let got = cargo_file(code, output, names);
        if got != want {
            failures.push(format!("{row}: got {got:?}; expected {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
