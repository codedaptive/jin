// codechi:test zut
use super::join_glued;

#[test]
fn joins_only_unambiguous_unquoted_statuses() {
    let mut failures = Vec::new();
    for (row, code, input, expected) in [
        ("bare failures", Some(101),
            "\nrunning 3 tests\ntest s ... ignored\ntest t ... x ok\ntest c ... y FAILED\nfailures:\nz ok\nw FAILED\n\ntest result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out",
            "\nrunning 3 tests\ntest s ... ignored\ntest t ... x ok\ntest c ... y FAILED\nfailures:\nz ok\nw FAILED\n\ntest result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out"),
        ("later suffix", Some(0),
            "\nrunning 1 test\ntest t ... line1\nprintok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out",
            "\nrunning 1 test\ntest t ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"),
        ("bare ignored", Some(0),
            "\nrunning 1 test\ntest t ... \nignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out",
            "\nrunning 1 test\ntest t ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out"),
        ("quoted ok", Some(101),
            "running 2 tests\ntest a ... helper\nok\ntest b ... FAILED\n\nfailures:\n\n---- b stdout ----\nok\n\nfailures:\n    b\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n",
            "running 2 tests\ntest a ... ok\ntest b ... FAILED\n\nfailures:\n\n---- b stdout ----\nok\n\nfailures:\n    b\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n"),
    ] {
        let got = join_glued(input.to_owned(), code);
        if got != expected {
            failures.push(format!("{row}: got {got:?}; expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
