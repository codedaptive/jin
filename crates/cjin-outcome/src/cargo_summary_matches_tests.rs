// codechi:test zut
use super::cargo_summary_matches;

#[test]
fn the_summary_agrees_with_the_exit_and_the_counts() {
    for (row, code, summary, passed, failed, want) in [
        ("one pass", Some(0), "ok. 1 passed; 0 failed; 0 ignored", 1, 0, Ok(())),
        ("one fail", Some(101), "FAILED. 0 passed; 1 failed; 0 ignored", 0, 1, Ok(())),
        ("pass with exit 101", Some(101), "ok. 1 passed; 0 failed", 1, 0, Err(("1 passed, 0 failed", "exit code 101"))),
        ("fail with exit 0", Some(0), "FAILED. 0 passed; 1 failed", 0, 1, Err(("0 passed, 1 failed", "exit code 0"))),
        ("no exit", None, "ok. 1 passed; 0 failed", 1, 0, Err(("1 passed, 0 failed", "no exit code"))),
        ("count differs", Some(0), "ok. 2 passed; 0 failed", 1, 0, Err(("2 passed, 0 failed", "exit code 0"))),
        ("word differs", Some(0), "FAILED. 1 passed; 0 failed", 1, 0, Err(("1 passed, 0 failed", "exit code 0"))),
    ] {
        let actual = cargo_summary_matches(code, summary, passed, failed);
        match want {
            Ok(()) => assert_eq!(actual, Ok(()), "{row}"),
            Err((counts, exit)) => {
                let why = actual.unwrap_err();
                assert!(why.contains(exit), "{row}: {why}");
                assert!(why.contains(counts), "{row}: {why}");
                assert!(why.replacen(counts, "", 1).contains(&format!("{passed} passed, {failed} failed")), "{row}: {why}");
            }
        }
    }
}
